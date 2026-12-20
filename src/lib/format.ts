/**
 * Money formatting utilities for Algerian Dinar (DZD)
 *
 * Money is stored as i64 centimes (1 DA = 100)
 * This function handles display formatting with proper locale
 */

type Language = 'ar' | 'fr' | 'en';

/**
 * Format number with thousands grouping
 * @param num - Number to format
 * @param lang - Language code
 * @returns Formatted number with appropriate separators
 */
function formatNumber(num: number, lang: Language): string {
  const isEnglish = lang === 'en';
  const str = num.toString();

  // Group by 3 digits from right
  const groups: string[] = [];
  for (let i = str.length; i > 0; i -= 3) {
    groups.unshift(str.substring(Math.max(0, i - 3), i));
  }

  const thousandsSep = isEnglish ? ',' : ' ';
  return groups.join(thousandsSep);
}

/**
 * Format money amount for display
 * @param cents - Amount in centimes (1 DA = 100 cents)
 * @param lang - Language code ('ar', 'fr', 'en')
 * @returns Formatted money string with Latin digits
 */
export function formatMoney(cents: number, lang: Language = 'ar'): string {
  // Validate input
  if (!Number.isInteger(cents)) {
    cents = Math.round(cents);
  }

  const isNegative = cents < 0;
  const absCents = Math.abs(cents);
  const da = Math.floor(absCents / 100);
  const subunit = absCents % 100;

  // Format DA part with appropriate grouping
  const formattedDa = formatNumber(da, lang);
  let result: string;

  if (subunit === 0) {
    result = formattedDa;
  } else {
    const decimalSep = lang === 'en' ? '.' : ',';
    const formattedSubunit = subunit.toString().padStart(2, '0');
    result = `${formattedDa}${decimalSep}${formattedSubunit}`;
  }

  // Add negative sign if needed
  if (isNegative) {
    result = `-${result}`;
  }

  // Add currency suffix based on language
  if (lang === 'ar') {
    result = `${result} د.ج`;
  } else {
    result = `${result} DA`;
  }

  return result;
}

/**
 * Parse money string to cents
 * @param value - String representation of money
 * @returns Amount in cents
 */
export function parseMoney(value: string): number {
  // Remove currency suffix and whitespace
  let cleanValue = value
    .replace(/د\.ج|DA/gi, '')
    .replace(/[ \u00A0\u202f]/g, '') // Remove spaces, nbsp, and narrow nbsp
    .trim();

  // Handle comma as decimal separator for French/Arabic format
  // Pattern: X,XX where , is decimal
  // But also need to remove thousands separators (spaces in French/Arabic)
  // Strategy: if there's a comma followed by exactly 2 digits and no period, treat comma as decimal
  if (cleanValue.includes(',')) {
    // If comma appears as decimal (before 2 digits at end), convert to period
    const decimalMatch = cleanValue.match(/(\d+),(\d{2})$/);
    if (decimalMatch && !cleanValue.includes('.')) {
      // Convert to decimal format using captured groups
      const [, whole, frac] = decimalMatch;
      cleanValue = `${whole}.${frac}`;
    } else {
      // Comma as thousands separator (English format)
      cleanValue = cleanValue.replace(/,/g, '');
    }
  }

  const parsed = parseFloat(cleanValue);
  return isNaN(parsed) ? 0 : Math.round(parsed * 100);
}