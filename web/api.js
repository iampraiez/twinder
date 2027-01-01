// Single HTTP client layer for twinder.
// Only sends compact ~4 KB mathematical fingerprints — raw tweets stay in the browser.

const API_BASE_URL = window.__API_BASE_URL__ ?? "";

async function request(path, options = {}) {
  const res = await fetch(`${API_BASE_URL}${path}`, {
    ...options,
    headers: {
      "Content-Type": "application/json",
      ...(options.headers || {}),
    },
  });

  const data = await res.json().catch(() => ({}));
  if (!res.ok) {
    const err = new Error(data.error || `Request failed (${res.status})`);
    err.code = data.code || null;
    err.status = res.status;
    throw err;
  }
  return data;
}

export function fetchHealth() {
  return request("/api/health");
}

export function fetchProfiles() {
  return request("/api/profiles");
}

export function getStoredEditKey(handle) {
  const clean = (handle || "").trim().replace(/^@+/, "").toLowerCase();
  return clean ? localStorage.getItem(`twinder_edit_key_${clean}`) : null;
}

export function storeEditKey(handle, key) {
  const clean = (handle || "").trim().replace(/^@+/, "").toLowerCase();
  if (clean && key) {
    localStorage.setItem(`twinder_edit_key_${clean}`, key);
  }
}

export function syncFingerprint(fingerprint) {
  const editKey = getStoredEditKey(fingerprint?.handle);
  const headers = editKey ? { "X-Edit-Key": editKey } : {};
  return request("/api/sync-fingerprint", {
    method: "POST",
    headers,
    body: JSON.stringify(fingerprint),
  });
}

export function deleteProfile(handle) {
  const editKey = getStoredEditKey(handle);
  const headers = editKey ? { "X-Edit-Key": editKey } : {};
  return request(`/api/profiles/${encodeURIComponent(handle)}`, {
    method: "DELETE",
    headers,
  });
}

export function fetchMatchPair(handleA, handleB, mode) {
  return request("/api/match", {
    method: "POST",
    body: JSON.stringify({ handle_a: handleA, handle_b: handleB, mode }),
  });
}

export function fetchTopMatches(handle, mode, pool) {
  return request("/api/top-matches", {
    method: "POST",
    body: JSON.stringify({ handle, mode, pool }),
  });
}
