export const hashString = (s: string): number => {
  let hash = 5381;
  for (let i = 0; i < s.length; i++) {
    hash = (hash << 5) + hash + s.charCodeAt(i);
  }
  return hash >>> 0;
};

export function toInteger(id: string) {
  let h = 0;
  for (let i = 0; i < id.length; i++) {
    h = (h << 5) - h + id.charCodeAt(i);
  }
  return h;
}

export const colorToHex = (color: string): string =>
  "#" + parseInt(color, 10).toString(16).padStart(6, "0");

export const cloneJSON = <T>(obj: T): T => JSON.parse(JSON.stringify(obj));

export function parseURLParams(url: string) {
  const inner = (part: string) => part.split("=");
  return url.split("&").map(inner);
}

export const formatLabel = (label: string) => label.trim();
