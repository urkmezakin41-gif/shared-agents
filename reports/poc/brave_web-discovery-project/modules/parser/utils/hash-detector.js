// STUB for PoC purposes only — NOT the real upstream file.
// The real hash-detector.js (~84KB of Markov log-probability tables) is only
// consulted by sanitizer.js when `options.strict === true`. This PoC calls
// sanitizeUrl() with default options (strict: false), so isHash() is never
// actually invoked. This stub exists solely so the unmodified upstream
// `sanitizer.js` module (copied verbatim next to this file) can be loaded
// under plain Node.js without pulling in the full real file or its native
// dependencies.
export function isHash(_str, _opts) {
  return false;
}
