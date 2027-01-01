import assert from "node:assert/strict";
import test from "node:test";

import { extractFingerprintLocally } from "./extractor.js";

const sourcePhrase = "a distinctly private archive sentence about uncommon lanterns";
const tweetsJs = `window.YTD.tweets.part0 = ${JSON.stringify([
  {
    tweet: {
      full_text: sourcePhrase,
      created_at: "Mon Dec 28 23:15:00 +0000 2026",
    },
  },
  {
    tweet: {
      full_text: "I enjoy building thoughtful language tools for curious people.",
      created_at: "Tue Dec 29 00:15:00 +0000 2026",
    },
  },
])}`;

async function extract(extractionMode = "lexicon") {
  return extractFingerprintLocally({
    handle: "local_test",
    tweetsJs,
    followingJs: `window.YTD.following.part0 = ${JSON.stringify([
      { following: { accountId: "123456789" } },
    ])}`,
    extractionMode,
  });
}

test("default and richer extractors preserve fingerprint shape and keep source text local", async () => {
  const baseline = await extract();
  const richer = await extract("richer");

  assert.deepEqual(Object.keys(richer), Object.keys(baseline));
  assert.deepEqual(Object.keys(richer.features), Object.keys(baseline.features));
  assert.equal(baseline.features.lsm_rates.length, 9);
  assert.equal(baseline.features.circadian_24h.length, 24);
  assert.ok(!JSON.stringify(baseline).includes(sourcePhrase));
  assert.ok(!JSON.stringify(richer).includes(sourcePhrase));
  assert.ok(
    !Object.keys(baseline.features.topic_clusters[0].terms).some((term) => term.startsWith("subword_")),
  );
  assert.ok(
    Object.keys(richer.features.topic_clusters[0].terms).some((term) => term.startsWith("subword_")),
  );
});

test("following identifiers are sent only as full-length SHA-256 digests", async () => {
  const fingerprint = await extract();
  assert.equal(fingerprint.following.length, 1);
  assert.match(fingerprint.following[0].handle, /^[0-9a-f]{64}$/);
  assert.notEqual(fingerprint.following[0].handle, "123456789");
});

test("non-English Unicode words remain available to interest features", async () => {
  const fingerprint = await extractFingerprintLocally({
    handle: "unicode_test",
    tweetsJs: `[{"tweet":{"full_text":"café música 東京 искусство","created_at":"Mon Dec 28 23:15:00 +0000 2026"}}]`,
  });
  const terms = Object.keys(fingerprint.features.topic_clusters[0].terms);
  assert.ok(terms.includes("café"));
  assert.ok(terms.includes("música"));
  assert.ok(terms.includes("東京"));
  assert.ok(terms.includes("искусство"));
});
