// 100% Browser-Side X Archive Feature Extractor for twinder.
// Raw tweets NEVER leave the user's device — only a ~4 KB mathematical fingerprint is synced.

const LSM_CATEGORIES = [
  new Set(["i", "me", "my", "mine", "myself", "you", "your", "yours", "yourself", "we", "us", "our", "ours", "he", "him", "his", "she", "her", "hers", "they", "them", "their", "theirs"]),
  new Set(["it", "its", "itself", "this", "that", "these", "those", "something", "anything", "nothing", "everything", "someone", "anyone", "everyone", "who", "what", "which", "whose"]),
  new Set(["a", "an", "the"]),
  new Set(["to", "of", "in", "for", "on", "with", "at", "by", "from", "about", "into", "through", "during", "before", "after", "above", "below", "between", "under", "over", "without", "within", "around", "against", "across"]),
  new Set(["am", "is", "are", "was", "were", "be", "been", "being", "have", "has", "had", "do", "does", "did", "will", "would", "shall", "should", "can", "could", "may", "might", "must"]),
  new Set(["very", "really", "just", "so", "too", "quite", "almost", "already", "still", "always", "never", "often", "sometimes", "actually", "literally", "basically", "honestly", "mostly", "probably", "definitely", "maybe", "perhaps", "now", "then", "here", "there"]),
  new Set(["and", "but", "or", "nor", "so", "yet", "because", "although", "though", "while", "if", "unless", "until", "since", "whereas", "whether", "however", "therefore"]),
  new Set(["no", "not", "never", "none", "nobody", "nothing", "neither", "nowhere", "cant", "cannot", "dont", "doesnt", "didnt", "wont", "wouldnt", "isnt", "arent", "wasnt", "werent", "havent", "hasnt", "shouldnt", "couldnt"]),
  new Set(["all", "some", "many", "much", "most", "few", "several", "enough", "more", "less", "least", "every", "each", "both", "half", "whole", "lot", "lots", "tons", "plenty", "any"]),
];

const STOPWORDS = new Set([
  "the", "and", "for", "that", "this", "with", "you", "your", "are", "was", "were", "have",
  "has", "had", "not", "but", "from", "they", "them", "their", "what", "when", "where", "who",
  "why", "how", "all", "just", "like", "about", "into", "out", "over", "than", "then", "too",
  "very", "can", "will", "would", "could", "should", "been", "being", "more", "most", "some",
  "one", "two", "also", "only", "even", "still", "now", "here", "there", "really", "actually",
  "literally", "people", "think", "know", "make", "time", "good", "great", "much", "want",
  "need", "going", "thing", "things", "because", "while", "after", "before", "https", "http",
  "www", "com", "dont", "cant", "wont", "its", "ive", "youre", "thats", "im", "rt", "via",
]);

const LEX = {
  openness: new Set(["idea", "ideas", "design", "art", "music", "film", "cinema", "philosophy", "theory", "curious", "wonder", "explore", "aesthetic", "creative", "experiment", "novel", "poetry", "architecture", "science", "abstract", "cosmos", "weird", "surreal", "imagine", "invent", "craft", "essay", "books", "reading", "taste", "minimal", "synthesis", "paradigm", "nuance", "metaphor"]),
  consc: new Set(["ship", "shipped", "build", "built", "plan", "planning", "focus", "discipline", "system", "systems", "schedule", "routine", "habit", "finish", "finished", "deadline", "quality", "metric", "benchmark", "architecture", "clean", "tested", "reliable", "process", "checklist", "iterate", "progress", "craftsmanship", "consistent", "structured", "goal", "goals"]),
  extra: new Set(["friends", "party", "hangout", "coffee", "dinner", "weekend", "everyone", "folks", "yall", "excited", "amazing", "love", "awesome", "fun", "lol", "lmao", "haha", "wild", "crazy", "vibe", "vibes", "meetup", "concert", "crowd", "energy", "chat", "talk", "talking"]),
  warmth: new Set(["thank", "thanks", "grateful", "appreciate", "kind", "kindness", "gentle", "warm", "sweet", "congrats", "proud", "happy", "glad", "lovely", "beautiful", "welcome", "support", "care", "caring", "empathy", "friend", "friends", "together", "helpful", "cheers", "hug", "love"]),
  hostility: new Set(["stupid", "idiot", "dumb", "trash", "garbage", "awful", "terrible", "pathetic", "clown", "fraud", "hate", "annoying", "worst", "nonsense", "ridiculous", "delusional", "mid", "ratio"]),
  dominance: new Set(["must", "never", "always", "obviously", "clearly", "wrong", "stop", "listen", "truth", "fact", "facts", "unpopular", "opinion", "actually", "hard", "take", "thread", "rule", "rules", "win", "winning", "lead", "command", "demand", "insist", "proven", "reality"]),
  yielding: new Set(["maybe", "perhaps", "might", "wondering", "curious", "anyone", "thoughts", "recommend", "suggestions", "please", "sorry", "honestly", "idk", "unsure", "learning", "trying", "ask"]),
  neuro: new Set(["anxious", "anxiety", "stress", "stressed", "overwhelmed", "tired", "exhausted", "burnout", "worried", "worry", "scared", "panic", "chaos", "spiral", "spiraling", "doom", "ugh", "screaming", "crying", "insomnia", "awake", "help", "pain", "rough", "struggling", "dread"]),
  fps: new Set(["i", "me", "my", "mine", "myself"]),
  valOpen: new Set(["freedom", "independent", "explore", "adventure", "new", "future", "experiment", "rebel", "create", "novel", "curious", "change", "disrupt", "play", "spontaneous", "art", "travel"]),
  valCons: new Set(["tradition", "family", "duty", "home", "stability", "safe", "safety", "respect", "classic", "heritage", "order", "discipline", "loyalty", "roots", "reliable", "steady", "protect"]),
  valTran: new Set(["community", "empathy", "justice", "fair", "fairness", "kindness", "open", "accessible", "climate", "earth", "nature", "equality", "care", "public", "shared", "humanity", "help"]),
  valEnha: new Set(["growth", "revenue", "scale", "founder", "startup", "win", "status", "ambition", "wealth", "elite", "top", "best", "hustle", "leverage", "optimize", "compete", "market", "capital"]),
  mft: [
    new Set(["care", "kind", "empathy", "gentle", "hurt", "harm", "protect", "safe", "heal", "support", "love"]),
    new Set(["fair", "fairness", "equal", "equality", "justice", "honest", "transparent", "rights", "merit", "bias"]),
    new Set(["team", "community", "loyal", "loyalty", "together", "crew", "family", "belong", "solidarity", "ours"]),
    new Set(["order", "rules", "respect", "leader", "leadership", "tradition", "standard", "discipline", "duty", "law"]),
    new Set(["pure", "clean", "sacred", "soul", "spirit", "beauty", "craft", "noble", "dignity", "integrity", "grace"]),
  ],
};

function clamp01(v) {
  return Math.max(0, Math.min(1, v));
}

function tokenize(text) {
  return (text || "")
    .toLowerCase()
    .normalize("NFKC")
    .split(/[^\p{L}\p{N}'#]+/u)
    .map((t) => t.replace(/^'+|'+$/g, "").replace(/'/g, ""))
    .filter((t) => t && !t.startsWith("http"));
}

function countHits(tokens, set) {
  let c = 0;
  for (const t of tokens) if (set.has(t)) c++;
  return c;
}

function stripYtdPrefix(raw) {
  const s = (raw || "").trim();
  const idx = s.indexOf("[");
  return idx >= 0 ? s.slice(idx) : s;
}

function sparseCosine(a, b) {
  let dot = 0;
  let na = 0;
  let nb = 0;
  for (const [k, v] of Object.entries(a)) {
    na += v * v;
    if (b[k]) dot += v * b[k];
  }
  for (const v of Object.values(b)) nb += v * v;
  const denom = Math.sqrt(na) * Math.sqrt(nb);
  return denom > 0 ? clamp01(dot / denom) : 0;
}

async function sha256Hex(str) {
  if (!globalThis.crypto?.subtle) {
    throw new Error("Secure following-ID hashing is unavailable in this browser context; omit following.js or use HTTPS.");
  }
  const buf = await globalThis.crypto.subtle.digest("SHA-256", new TextEncoder().encode(str));
  return Array.from(new Uint8Array(buf))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

// Fixed hashed character n-grams add local topical signal without storing source phrases.
function addSubwordFeatures(topicClusters, posts) {
  const dimensions = 24;
  const buckets = new Array(dimensions).fill(0);
  for (const post of posts) {
    for (const token of tokenize(post.text)) {
      const chars = Array.from(token);
      for (let size = 3; size <= 4; size++) {
        for (let i = 0; i + size <= chars.length; i++) {
          const gram = chars.slice(i, i + size).join("");
          let hash = 2166136261;
          for (let j = 0; j < gram.length; j++) {
            hash = Math.imul(hash ^ gram.charCodeAt(j), 16777619);
          }
          buckets[(hash >>> 0) % dimensions]++;
        }
      }
    }
  }

  const cluster = topicClusters[0];
  if (!cluster) return;
  const norm = Math.sqrt(buckets.reduce((sum, count) => sum + count * count, 0));
  if (norm === 0) return;
  for (let i = 0; i < dimensions; i++) {
    if (buckets[i] > 0) {
      cluster.terms[`subword_${String(i).padStart(2, "0")}`] =
        Number(((buckets[i] / norm) * 0.35).toFixed(4));
    }
  }
}

/**
 * Parses X Archive `tweets.js` (+ optional `following.js`) completely inside the browser
 * and returns a ~4 KB UserFingerprint ready for POST /api/sync-fingerprint.
 */
export async function extractFingerprintLocally({
  handle,
  displayName,
  bio,
  tweetsJs,
  followingJs,
  extractionMode = "lexicon",
}) {
  const cleanHandle = (handle || "").trim().replace(/^@+/, "").toLowerCase();
  if (!cleanHandle) throw new Error("Enter your X handle before indexing.");

  let rawItems;
  try {
    rawItems = JSON.parse(stripYtdPrefix(tweetsJs));
  } catch {
    throw new Error("Could not parse tweets.js — make sure you selected the file from your X Archive data/ folder.");
  }
  if (!Array.isArray(rawItems) || rawItems.length === 0) {
    throw new Error("No tweets found in tweets.js.");
  }

  // Analyze up to 1,200 newest posts right in the browser (zero upload overhead!)
  const posts = [];
  for (const item of rawItems.slice(0, 1200)) {
    const obj = item?.tweet || item;
    const text = String(obj?.full_text || obj?.text || "").trim();
    if (!text) continue;
    const dt = new Date(obj?.created_at || Date.now());
    const validDate = Number.isNaN(dt.getTime()) ? new Date() : dt;
    const isRepost = text.startsWith("RT @");
    const isReply = Boolean(obj?.in_reply_to_status_id_str || obj?.in_reply_to_status_id) || text.startsWith("@");
    posts.push({ text, createdAt: validDate, isRepost, isReply });
  }

  if (posts.length === 0) throw new Error("No readable tweets found in this archive.");

  const authored = posts.filter((p) => !p.isRepost);
  const authoredTokens = [];
  let totalChars = 0;
  let replyCount = 0;
  let exclCount = 0;
  let qCount = 0;
  let lowerCount = 0;

  for (const p of authored) {
    authoredTokens.push(...tokenize(p.text));
    totalChars += p.text.length;
    if (p.isReply) replyCount++;
    if (p.text.includes("!")) exclCount++;
    if (p.text.includes("?")) qCount++;
    const letters = p.text.match(/\p{L}/gu) || [];
    if (letters.length > 0) {
      const lowers = letters.filter((c) => c === c.toLowerCase()).length;
      if (lowers / letters.length > 0.94) lowerCount++;
    }
  }

  const bioTokens = tokenize(bio || "");
  const styleTokens = authoredTokens.length ? authoredTokens : bioTokens;
  const nWords = Math.max(1, styleTokens.length);
  const nAuth = Math.max(1, authored.length);

  // Pillar 1: Pennebaker-Ireland LSM
  const lsmRates = LSM_CATEGORIES.map((set) => countHits(styleTokens, set) / nWords);
  const totalFnRate = lsmRates.reduce((a, b) => a + b, 0);
  const englishSignal = clamp01(totalFnRate / 0.22);

  const avgPostLength = authored.length ? totalChars / nAuth : (bio || "").length;
  const replyRatio = replyCount / nAuth;
  const exclamationRate = exclCount / nAuth;
  const questionRate = qCount / nAuth;
  const lowercaseRatio = lowerCount / nAuth;

  // Pillar 2: Big Five + Interpersonal Circumplex
  const uniqueWords = new Set(styleTokens).size;
  const ttr = clamp01(uniqueWords / Math.pow(nWords, 0.85));

  const openness = clamp01(0.32 + 0.35 * ttr + Math.min(0.45, (countHits(styleTokens, LEX.openness) / nWords) * 12));
  const conscientiousness = clamp01(
    0.35 +
      Math.min(0.42, (countHits(styleTokens, LEX.consc) / nWords) * 14) +
      (1 - lowercaseRatio) * 0.14 +
      Math.min(0.12, avgPostLength / 260)
  );
  const extraversion = clamp01(
    0.28 +
      Math.min(0.36, (countHits(styleTokens, LEX.extra) / nWords) * 14) +
      replyRatio * 0.22 +
      exclamationRate * 0.18
  );
  const hostRate = countHits(styleTokens, LEX.hostility) / nWords;
  const agreeableness = clamp01(
    0.52 +
      Math.min(0.38, (countHits(styleTokens, LEX.warmth) / nWords) * 14) -
      Math.min(0.42, hostRate * 18) +
      questionRate * 0.08
  );
  const neuroticism = clamp01(
    0.22 +
      Math.min(0.5, (countHits(styleTokens, LEX.neuro) / nWords) * 16) +
      Math.min(0.2, (countHits(styleTokens, LEX.fps) / nWords) * 3) +
      Math.min(0.15, hostRate * 8)
  );

  const warmth = clamp01(0.65 * agreeableness + 0.35 * extraversion);
  const dominance = clamp01(
    0.35 +
      Math.min(0.35, (countHits(styleTokens, LEX.dominance) / nWords) * 14) -
      Math.min(0.25, (countHits(styleTokens, LEX.yielding) / nWords) * 12) +
      (1 - replyRatio - 0.5) * 0.22 -
      questionRate * 0.18
  );

  // Pillar 3: Schwartz Values + Moral Foundations
  const allTokens = [];
  for (const p of posts) allTokens.push(...tokenize(p.text));
  allTokens.push(...bioTokens);
  const nAll = Math.max(1, allTokens.length);

  const schwartzOpennessAxis = Math.max(
    -1,
    Math.min(1, ((countHits(allTokens, LEX.valOpen) - countHits(allTokens, LEX.valCons)) / nAll) * 35)
  );
  const schwartzTranscendenceAxis = Math.max(
    -1,
    Math.min(1, ((countHits(allTokens, LEX.valTran) - countHits(allTokens, LEX.valEnha)) / nAll) * 35)
  );
  const schwartzAngleRad = Math.atan2(schwartzTranscendenceAxis, schwartzOpennessAxis);

  const mftCounts = LEX.mft.map((s) => 0.5 + countHits(allTokens, s));
  const mftSum = mftCounts.reduce((a, b) => a + b, 0);
  const moralFoundations = mftCounts.map((c) => c / mftSum);

  // Pillar 4: Multi-facet Topic Clusters (compact top-18 terms per cluster so fingerprint stays ~4 KB!)
  const globalCounts = new Map();
  const postVecs = [];
  for (const p of posts) {
    const vec = {};
    for (const rawTok of tokenize(p.text)) {
      const tok = rawTok.replace(/^#+/, "");
      const shortScriptToken =
        Array.from(tok).length >= 2 &&
        /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]/u.test(tok);
      if ((Array.from(tok).length < 3 && !shortScriptToken) || STOPWORDS.has(tok) || /^\d+$/.test(tok)) continue;
      vec[tok] = (vec[tok] || 0) + 1;
      globalCounts.set(tok, (globalCounts.get(tok) || 0) + 1);
    }
    const keys = Object.keys(vec);
    if (keys.length) {
      const norm = Math.sqrt(keys.reduce((s, k) => s + vec[k] * vec[k], 0)) || 1;
      for (const k of keys) vec[k] /= norm;
      postVecs.push(vec);
    }
  }

  const centroids = [];
  for (const pv of postVecs) {
    let bestIdx = -1;
    let bestSim = 0;
    for (let i = 0; i < centroids.length; i++) {
      const sim = sparseCosine(pv, centroids[i].terms);
      if (sim > bestSim) {
        bestSim = sim;
        bestIdx = i;
      }
    }
    if (bestSim >= 0.14 || centroids.length >= 4) {
      const c = centroids[bestIdx >= 0 ? bestIdx : 0];
      for (const [k, v] of Object.entries(pv)) c.terms[k] = (c.terms[k] || 0) + v;
      c.count++;
    } else {
      centroids.push({ terms: { ...pv }, count: 1 });
    }
  }

  const totalAssigned = Math.max(1, centroids.reduce((s, c) => s + c.count, 0));
  const topicClusters = centroids
    .map((c) => {
      const entries = Object.entries(c.terms)
        .sort((a, b) => b[1] - a[1])
        .slice(0, 18);
      const norm = Math.sqrt(entries.reduce((s, [, v]) => s + v * v, 0)) || 1;
      const terms = {};
      for (const [k, v] of entries) terms[k] = Number((v / norm).toFixed(4));
      const label = entries.slice(0, 2).map(([k]) => k).join(" · ") || "general";
      return { label, weight: Number((c.count / totalAssigned).toFixed(4)), terms };
    })
    .sort((a, b) => b.weight - a.weight);

  if (extractionMode === "richer") {
    addSubwordFeatures(topicClusters, authored);
  }

  const topKeywords = [...globalCounts.entries()]
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
    .slice(0, 10)
    .map(([k]) => k);

  // Pillar 5: 24-hour UTC Circadian Histogram
  const hourCounts = new Array(24).fill(0);
  let minTs = Infinity;
  let maxTs = -Infinity;
  for (const p of posts) {
    hourCounts[p.createdAt.getUTCHours()]++;
    const ts = p.createdAt.getTime();
    if (ts < minTs) minTs = ts;
    if (ts > maxTs) maxTs = ts;
  }
  const totalH = hourCounts.reduce((a, b) => a + b, 0) || 1;
  const circadian24h = hourCounts.map((c) => Number((c / totalH).toFixed(5)));
  let peakHourUtc = 12;
  let bestH = -1;
  for (let h = 0; h < 24; h++) {
    if (circadian24h[h] > bestH) {
      bestH = circadian24h[h];
      peakHourUtc = h;
    }
  }
  const spanDays = maxTs > minTs ? Math.max(1, (maxTs - minTs) / 86_400_000) : 1;
  const postsPerDay = Number((posts.length / spanDays).toFixed(3));

  // Pillar 6: Zero-knowledge SHA-256 hashed following IDs
  const following = [];
  if (followingJs && followingJs.trim()) {
    let fItems;
    try {
      fItems = JSON.parse(stripYtdPrefix(followingJs));
    } catch {
      fItems = [];
    }
    if (Array.isArray(fItems)) {
      for (const item of fItems.slice(0, 400)) {
        const id = String(item?.following?.accountId || item?.accountId || item?.handle || "").trim();
        if (id) {
          following.push({ handle: await sha256Hex(id.toLowerCase()), followers_count: 1200 });
        }
      }
    }
  }

  return {
    handle: cleanHandle,
    display_name: (displayName || "").trim() || cleanHandle,
    bio: (bio || "").trim() || `Joined twinder locally · ${authored.length} posts analyzed`,
    platform: "x_archive",
    post_count: posts.length,
    joined_at: new Date().toISOString(),
    following,
    tags: topKeywords.slice(0, 4),
    features: {
      handle: cleanHandle,
      original_post_count: authored.length,
      total_word_count: styleTokens.length,
      lsm_rates: lsmRates,
      english_signal: englishSignal,
      avg_post_length: avgPostLength,
      reply_ratio: replyRatio,
      exclamation_rate: exclamationRate,
      question_rate: questionRate,
      lowercase_ratio: lowercaseRatio,
      openness,
      conscientiousness,
      extraversion,
      agreeableness,
      neuroticism,
      warmth,
      dominance,
      schwartz_angle_rad: schwartzAngleRad,
      schwartz_openness_axis: schwartzOpennessAxis,
      schwartz_transcendence_axis: schwartzTranscendenceAxis,
      moral_foundations: moralFoundations,
      topic_clusters: topicClusters,
      top_keywords: topKeywords,
      circadian_24h: circadian24h,
      posts_per_day: postsPerDay,
      peak_hour_utc: peakHourUtc,
    },
  };
}
