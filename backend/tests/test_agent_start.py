from types import SimpleNamespace

import pytest

from app.services import agent_lookup, agents, claude_code, cmd_chat

WIN = "win32"
ENV = {"COMSPEC": "cmd.exe", "PATH": ""}
NPM_SHIM = """@ECHO off
GOTO start
:find_dp0
SET dp0=%~dp0
EXIT /b
:start
SETLOCAL
CALL :find_dp0

IF EXIST "%dp0%\\node.exe" (
  SET "_prog=%dp0%\\node.exe"
) ELSE (
  SET "_prog=node"
  SET PATHEXT=%PATHEXT:;.JS;=;%
)

endLocal & goto #_undefined_# 2>NUL || title %COMSPEC% & "%_prog%"  "%dp0%\\node_modules\\pkg\\cli.js" %*
"""


def shim(tmp_path, body: str = NPM_SHIM, node: bool = True):
    (tmp_path / "node_modules" / "pkg").mkdir(parents=True)
    (tmp_path / "node_modules" / "pkg" / "cli.js").write_text("", encoding="utf-8")
    if node:
        (tmp_path / "node.exe").write_bytes(b"")
    path = tmp_path / "claude.cmd"
    path.write_text(body, encoding="utf-8")
    return str(path)


def test_an_npm_shim_starts_its_script_with_node_and_no_command_interpreter(tmp_path):
    path = shim(tmp_path)
    argv = agent_lookup.start_argv([path, "-p", 'make it 5" taller & smoother'], ENV, WIN)
    assert argv == [str(tmp_path / "node.exe"), str(tmp_path / "node_modules" / "pkg" / "cli.js"), "-p", 'make it 5" taller & smoother']


def test_an_exe_named_by_a_shim_starts_directly(tmp_path):
    (tmp_path / "bin").mkdir()
    (tmp_path / "bin" / "tool.exe").write_bytes(b"")
    path = tmp_path / "tool.cmd"
    path.write_text('@"%~dp0\\bin\\tool.exe"   %*\r\n', encoding="utf-8")
    assert agent_lookup.start_argv([str(path), "--version"], ENV, WIN) == [str(tmp_path / "bin" / "tool.exe"), "--version"]


REFUSED_WORDS = ["a\nb", "tab\there\x07", "del\x7f", "%PATH%", "50%", 'say "hi"', "x&y", "a|b", "a>b", "a<b", "a^b", "(a)", "hi!",
                 "a & b", "(x y)", "make it 50% taller", 'a "b c"', "one | two", "wow! nice"]


@pytest.mark.parametrize("word", REFUSED_WORDS)
def test_a_plain_cmd_refuses_words_the_command_interpreter_would_change(tmp_path, word):
    path = tmp_path / "plain.cmd"
    path.write_text("@echo %*\r\n", encoding="utf-8")
    with pytest.raises(agent_lookup.Unsafe, match="standard input or a file"):
        agent_lookup.start_argv([str(path), word], ENV, WIN)


def test_a_plain_cmd_passes_plain_words_through_the_command_interpreter(tmp_path):
    path = tmp_path / "plain.cmd"
    path.write_text("@echo %*\r\n", encoding="utf-8")
    argv = agent_lookup.start_argv([str(path), "--version", "a b", "C:\\work\\model.fsc", "--name=x.y"], ENV, WIN)
    assert argv == ["cmd.exe", "/c", str(path), "--version", "a b", "C:\\work\\model.fsc", "--name=x.y"]


def test_a_plain_cmd_in_a_folder_with_parentheses_still_starts(tmp_path):
    folder = tmp_path / "Program Files (x86)"
    folder.mkdir()
    path = folder / "plain.cmd"
    path.write_text("@echo %*\r\n", encoding="utf-8")
    assert agent_lookup.start_argv([str(path), "--version"], ENV, WIN) == ["cmd.exe", "/c", str(path), "--version"]
    with pytest.raises(agent_lookup.Unsafe):
        agent_lookup.start_argv([str(path), "(x86)"], ENV, WIN)


@pytest.mark.parametrize("name", ["a&b", "50%", 'q"t', "hi!"])
def test_a_plain_cmd_whose_path_holds_interpreter_characters_is_refused(tmp_path, name):
    folder = tmp_path / name
    folder.mkdir()
    path = folder / "plain.cmd"
    path.write_text("@echo %*\r\n", encoding="utf-8")
    with pytest.raises(agent_lookup.Unsafe):
        agent_lookup.start_argv([str(path), "--version"], ENV, WIN)


@pytest.mark.parametrize("word", REFUSED_WORDS)
def test_an_npm_shim_passes_any_word_unchanged_without_the_command_interpreter(tmp_path, word):
    path = shim(tmp_path)
    argv = agent_lookup.start_argv([path, word], ENV, WIN)
    assert argv[0] == str(tmp_path / "node.exe") and argv[-1] == word and "cmd.exe" not in argv


def test_a_shim_that_reaches_outside_its_folder_is_not_followed(tmp_path):
    path = shim(tmp_path, NPM_SHIM.replace("node_modules\\pkg\\cli.js", "..\\cli.js"))
    with pytest.raises(agent_lookup.Unsafe):
        agent_lookup.start_argv([path, "x&y"], ENV, WIN)


def test_an_exe_starts_directly_whatever_its_words(tmp_path):
    words = [str(tmp_path / "claude.exe"), 'a "b" & c']
    assert agent_lookup.start_argv(words, ENV, WIN) == words


def test_chat_passes_its_tool_token_only_in_the_environment_and_ends_it_after_the_answer(monkeypatch):
    seen: dict = {}

    def popen(argv, env=None, **_):
        token = env[agents.INAPP_VAR]
        seen.update(argv=" ".join(argv), token=token, live=agents.is_inapp(token))
        raise OSError(2, "stand-in")

    real = cmd_chat.subprocess
    monkeypatch.setattr(cmd_chat, "subprocess", SimpleNamespace(Popen=popen, DEVNULL=real.DEVNULL, PIPE=real.PIPE, SubprocessError=real.SubprocessError))
    monkeypatch.setitem(cmd_chat.STATE, "busy", True)
    cmd_chat._run("hello", "/bin/claude", ".")
    assert seen["live"]
    assert seen["token"] not in seen["argv"] and agents.INAPP_TOKEN not in seen["argv"]
    assert "${" + agents.INAPP_VAR + "}" in claude_code.mcp_config()
    assert not agents.is_inapp(seen["token"])


@pytest.mark.parametrize("name", ["plain.cmd.", "plain.CMD ", "plain.bat. ."])
def test_a_cmd_named_with_trailing_dots_or_spaces_is_still_checked(tmp_path, name):
    path = tmp_path / "plain.cmd"
    path.write_text("@echo %*\r\n", encoding="utf-8")
    with pytest.raises(agent_lookup.Unsafe):
        agent_lookup.start_argv([str(tmp_path / name), "x&y"], ENV, WIN)


@pytest.mark.parametrize("target", ["node_modules/../../cli.js", "C:cli.js", ".. \\cli.js"])
def test_a_shim_target_with_other_separators_or_a_drive_is_not_followed(tmp_path, target):
    inner = tmp_path / "inner"
    inner.mkdir()
    for spot in (tmp_path / "cli.js", inner / "C:cli.js", inner / ".. " / "cli.js"):
        spot.parent.mkdir(exist_ok=True)
        spot.write_text("", encoding="utf-8")
    path = shim(inner, NPM_SHIM.replace("node_modules\\pkg\\cli.js", target))
    with pytest.raises(agent_lookup.Unsafe):
        agent_lookup.start_argv([path, "x&y"], ENV, WIN)


def test_a_shim_whose_node_is_itself_a_cmd_is_not_started_directly(tmp_path, monkeypatch):
    path = shim(tmp_path, node=False)
    node = tmp_path / "bin" / "node.cmd"
    node.parent.mkdir()
    node.write_text("@echo %*\r\n", encoding="utf-8")
    monkeypatch.setattr(agent_lookup.shutil, "which", lambda name, path=None: str(node))
    with pytest.raises(agent_lookup.Unsafe):
        agent_lookup.start_argv([path, "x&y"], ENV, WIN)
