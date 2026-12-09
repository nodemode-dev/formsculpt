"""Times the WebGPU smoothing prototype (gpu_smooth.mjs) against the same passes on the CPU in Chromium, and checks
they agree, for a dab the size of a 0.25 radius smooth on the 1.3M sphere and for a whole-mesh smooth of a million
vertices. Needs Python Playwright with Chromium; on a machine with no GPU, Chromium's software adapter stands in, so
its timings say nothing about a real GPU, only the agreement does.
Run: python3 frontend/e2e/gpu_smooth_bench.py [--software]
"""

import functools
import http.server
import json
import pathlib
import sys
import threading

from playwright.sync_api import sync_playwright

HERE = pathlib.Path(__file__).parent
PAGE = """<!doctype html><script type="module">
import { GpuSmooth, smoothCpu, gridProblem } from './gpu_smooth.mjs';
window.bench = async (cases) => {
  const gpu = await GpuSmooth.create();
  if (!gpu) return { error: 'no WebGPU adapter' };
  const out = [];
  for (const [label, n, radius, passes] of cases) {
    const problem = gridProblem(n, radius, passes);
    await gpu.run(problem);
    const g = await gpu.run(problem);
    const c = smoothCpu(problem);
    let worst = 0;
    for (let i = 0; i < c.positions.length; i++) worst = Math.max(worst, Math.abs(c.positions[i] - g.positions[i]));
    out.push({ label, vertices: problem.count, passes, cpu_ms: Math.round(c.ms * 10) / 10, gpu_ms: Math.round(g.ms * 10) / 10, worst_difference: worst });
  }
  return out;
};
</script>"""


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".mjs": "text/javascript"}

    def do_GET(self):
        if self.path in ("/", "/index.html"):
            body = PAGE.encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/html")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        super().do_GET()

    def log_message(self, *args):
        pass


def main() -> None:
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=str(HERE)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    args = ["--enable-unsafe-webgpu"] + (["--use-webgpu-adapter=swiftshader"] if "--software" in sys.argv else [])
    cases = [["one dab", 400, 55.0, 64], ["whole mesh", 1100, 540.0, 16]]
    with sync_playwright() as p:
        browser = p.chromium.launch(args=args)
        page = browser.new_page()
        page.goto(f"http://127.0.0.1:{server.server_address[1]}/")
        print(json.dumps(page.evaluate("cases => window.bench(cases)", cases), indent=1))
        browser.close()
    server.shutdown()


if __name__ == "__main__":
    main()
