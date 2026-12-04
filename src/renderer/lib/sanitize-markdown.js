import DOMPurify from 'dompurify';

/** @param {string} html */
export function sanitizeMarkdown(html) {
  return DOMPurify.sanitize(html, { USE_PROFILES: { html: true } });
}
