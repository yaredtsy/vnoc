// Vite's `?inline`: the file's bytes as a `data:` URL string.
declare module "*.woff2?inline" {
  const url: string;
  export default url;
}
