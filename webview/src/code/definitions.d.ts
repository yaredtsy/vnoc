// Monaco ships no types for the definition of a language. Only its `conf` is used: the comments and brackets; the colours are Shiki's.
declare module "monaco-editor/languages/definitions/python/python.js" {
  export const conf: import("monaco-editor/editor/editor.api.js").languages.LanguageConfiguration;
}
declare module "monaco-editor/languages/definitions/javascript/javascript.js" {
  export const conf: import("monaco-editor/editor/editor.api.js").languages.LanguageConfiguration;
}
declare module "monaco-editor/languages/definitions/rust/rust.js" {
  export const conf: import("monaco-editor/editor/editor.api.js").languages.LanguageConfiguration;
}
declare module "monaco-editor/languages/definitions/typescript/typescript.js" {
  export const conf: import("monaco-editor/editor/editor.api.js").languages.LanguageConfiguration;
}
