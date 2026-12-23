export const APP_NAME = 'FormSculpt';

export function brandMark(size: number, label = 'formsculpt'): string {
  return `<img class="fs-mark" src="/formsculpt-logo.png" width="${size}" height="${size}" alt="${label}" draggable="false">`;
}
