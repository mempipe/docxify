// What a link in a document may open, and what a typed address becomes.

/**
 * Where a document's link may lead from the page: web and email addresses.
 * Anything else, such as `javascript:`, could run in the page, so it never
 * opens.
 */
export function openable(href: string): string | null {
  try {
    const url = new URL(href);
    return url.protocol === "http:" || url.protocol === "https:" || url.protocol === "mailto:" ? url.href : null;
  } catch {
    return null;
  }
}

/**
 * What someone typed as a link, as the document will hold it: an address
 * without a scheme is a web address, or an email one if it looks like one,
 * and `#` names a bookmark. Null for anything a link should not hold.
 */
export function linkTarget(typed: string): string | null {
  const text = typed.trim();
  if (text.startsWith("#")) return /^#\S+$/.test(text) ? text : null;
  let target = `https://${text}`;
  if (/^(https?|ftp):\/\//i.test(text) || /^(mailto|tel):/i.test(text)) target = text;
  else if (/^[^\s@/]+@[^\s@/]+\.[^\s@/]+$/.test(text)) target = `mailto:${text}`;
  try {
    new URL(target);
    return text && !/\s/.test(text) ? target : null;
  } catch {
    return null;
  }
}
