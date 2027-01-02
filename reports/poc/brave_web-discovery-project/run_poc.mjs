// PoC: brave/web-discovery-project — sanitizeUrl() fails to recognize
// IPv6 loopback / link-local / unique-local addresses as "private", so
// such URLs are returned as "safe" (fully unmasked, including path and
// query string) and would be eligible for collection by the WDP telemetry
// pipeline (via the "maskU"/"relaxedMaskU" pattern transforms in
// modules/parser/patterns.js, which call sanitizeUrl(url).safeUrl with
// default options).
//
// This script imports the REAL, unmodified upstream
// modules/parser/utils/sanitizer.js (copied verbatim from the raw recon
// data fetched from
// https://raw.githubusercontent.com/brave/web-discovery-project/main/modules/parser/utils/sanitizer.js)
// next to this script. The only non-real files are two tiny stubs for its
// two imports ("tldts" and "./hash-detector.js"), which are not exercised
// by the test cases below (see comments in those stub files for why).
//
// Run: node run_poc.mjs

import { sanitizeUrl } from "./modules/parser/utils/sanitizer.js";

const cases = [
  // Control: the two forms that ARE correctly blocked today.
  { url: "http://127.0.0.1:8080/admin?token=abcdefghijklmnop", expect: "dropped" },
  { url: "http://localhost:8080/admin?token=abcdefghijklmnop", expect: "dropped" },

  // Bypass: IPv6 loopback — logically identical to 127.0.0.1/localhost,
  // but isPrivateHostname() only has literal string checks for
  // "localhost" and "127.0.0.1", and looksLikeIPv4Address() cannot match
  // bracketed IPv6 syntax either.
  { url: "http://[::1]:8080/admin?token=abcdefghijklmnop", expect: "SHOULD be dropped" },

  // Bypass: IPv6 link-local (fe80::/10) — same class of address as what
  // core/sources/url.ts's isPrivateIP() already recognizes as private,
  // but sanitizer.js's own isPrivateHostname() does not.
  { url: "http://[fe80::1234:5]/internal-dashboard?session=abcdefghijklmnop", expect: "SHOULD be dropped" },

  // Bypass: IPv6 unique local address (fc00::/7, the IPv6 equivalent of
  // RFC1918 private IPv4 space) — same story.
  { url: "http://[fd12:3456:789a::1]/secrets?key=abcdefghijklmnop", expect: "SHOULD be dropped" },

  // Bypass: IPv4-mapped IPv6 loopback. The WHATWG URL parser normalizes
  // this to "[::ffff:7f00:1]", which again matches neither check.
  { url: "http://[::ffff:127.0.0.1]/admin?token=abcdefghijklmnop", expect: "SHOULD be dropped" },
];

let anyBypass = false;
for (const { url, expect } of cases) {
  const { result, safeUrl, reason } = sanitizeUrl(url);
  const bypassed = result !== "dropped" && expect.startsWith("SHOULD");
  if (bypassed) anyBypass = true;
  console.log(
    `${bypassed ? "[BYPASS]" : "[ok]    "} input=${url}\n` +
      `          expected=${expect} actual_result=${result} reason=${reason ?? "-"} ` +
      `safeUrl_returned_to_caller=${JSON.stringify(safeUrl)}\n`,
  );
}

console.log(
  anyBypass
    ? "\n==> CONFIRMED: sanitizeUrl() treats IPv6 loopback/link-local/ULA URLs as SAFE " +
        "and returns them UNMASKED (full URL incl. path+query), even though the " +
        "equivalent IPv4/hostname forms are dropped. Exit code 1."
    : "\n==> Not reproduced.",
);
process.exit(anyBypass ? 1 : 0);
