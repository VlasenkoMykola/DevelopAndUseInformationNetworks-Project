function download_url_old_version(url,name) {
   const a = document.createElement('a'); a.href = url; a.click();
}

// Helper: parse filename from Content-Disposition, if present
function filenameFromContentDisposition(dispo) {
  if (!dispo) return null;
  // RFC 5987 / 6266 basic handling
  const utf8 = dispo.match(/filename\*\s*=\s*UTF-8''([^;]+)/i);
  if (utf8) return decodeURIComponent(utf8[1].replace(/"/g, ''));
  const plain = dispo.match(/filename\s*=\s*"?([^";]+)"?/i);
  return plain ? plain[1] : null;
}

/**
 * Download a file without leaving the page.
 * @param {string} url
 * @param {string} [suggestedName] - optional filename hint
 */
async function download_url(url, suggestedName) {
  // Fast path: same-origin (or CORS-allowed) download attribute
  try {
    const sameOrigin = new URL(url, location.href).origin === location.origin;
    if (sameOrigin) {
      const a = document.createElement('a');
      a.href = url;
      a.download = suggestedName || ''; // empty lets browser pick name
      a.style.display = 'none';
      document.body.appendChild(a);
      a.click();
      a.remove();
      return;
    }
  } catch {
    // If URL parsing fails, just proceed to fetch fallback
  }

  // Robust fallback: fetch -> blob -> object URL
  try {
    const res = await fetch(url, { credentials: 'include' });
    if (!res.ok) throw new Error(`Download failed: ${res.status}`);
    const blob = await res.blob();

    // choose a filename
    const headerName = filenameFromContentDisposition(res.headers.get('Content-Disposition'));
    const filename = suggestedName || headerName || 'file-download';

    const objectUrl = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = objectUrl;
    a.download = filename;
    a.style.display = 'none';
    document.body.appendChild(a);
    a.click();
    a.remove();
    // give the browser a tick before revoking
    setTimeout(() => URL.revokeObjectURL(objectUrl), 1000);
  } catch (err) {
    console.error(err);
    // Optional: show a toast/UI error to the user
  }
}
