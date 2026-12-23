// Only in development builds: what went wrong in the page since its first moment, for tests/windows.mjs to read. The
// webview of Linux has no other way to tell it.
{
  const problems = [];
  Object.defineProperty(window, "__problems", { value: problems });
  const note = (...what) => problems.push(what.map(String).join(" "));
  addEventListener("securitypolicyviolation", (e) => note("policy:", e.violatedDirective, e.blockedURI, e.sourceFile, e.lineNumber));
  addEventListener("error", (e) => note("error:", e.message ?? `cannot load ${e.target?.src ?? e.target?.href}`), true);
  addEventListener("unhandledrejection", (e) => note("rejection:", e.reason));
  for (const level of ["error", "warn"]) {
    const write = console[level];
    console[level] = (...what) => {
      note(`${level}:`, ...what);
      write.apply(console, what);
    };
  }
}
