/**
 * Money formatting utilities for Algerian Dinar (DZD)
 * Prices are stored in centimes: 1 DA = 100 centimes
 */

/**
 * Format money from centimes to DZD string
 * @param cents - Amount in centimes (i64)
 * @param locale - Optional locale for formatting ('ar', 'fr', 'en')
 * @returns Formatted string
 */
export function formatMoney(cents: number | bigint, locale?: string): string {
  const absCents = Math.abs(Number(cents));
  const dollars = Math.floor(absCents / 100);
  const remainder = absCents % 100;
  const sign = cents < 0 ? '-' : '';
  
  if (locale === 'en') {
    // English format with comma separator
    const formatted = dollars.toLocaleString('en-US');
    if (remainder === 0) {
      return `${sign}${formatted} DA`;
    }
    return `${sign}${formatted}.${remainder.toString().padStart(2, '0')} DA`;
  } else if (locale === 'fr') {
    // French format with space separator
    const frenchFormatted = formatWithSpaces(dollars);
    if (remainder === 0) {
      return `${sign}${frenchFormatted} DA`;
    }
    return `${sign}${frenchFormatted},${remainder.toString().padStart(2, '0')} DA`;
  } else {
    // Arabic format (default) with space separator and comma
    const arabicFormatted = formatWithSpaces(dollars);
    if (remainder === 0) {
      return `${sign}${arabicFormatted} د.ج`;
    }
    return `${sign}${arabicFormatted},${remainder.toString().padStart(2, '0')} د.ج`;
  }
}

/**
 * Format number with space grouping (every 3 digits from right)
 * 1234567 -> "1 234 567"
 */
function formatWithSpaces(num: number): string {
  const s = num.toString();
  const groups: string[] = [];
  for (let i = s.length; i > 0; i -= 3) {
    groups.unshift(s.substring(Math.max(0, i - 3), i));
  }
  return groups.join(' ');
}

/**
 * Parse DZD string to centimes
 * @param value - String like "1500.00 DA" or "1500 د.ج"
 * @returns Amount in centimes as number
 */
export function parseMoney(value: string): number {
  // Remove currency suffix and normalize
  const cleaned = value
    .replace(/DA|د\.ج/g, '')
    .replace(/[^\d.,\-\s]/g, '')
    .replace(/\s/g, ''); // Remove all spaces
  
  // Detect decimal separator
  const hasPeriod = cleaned.includes('.');
  const hasComma = cleaned.includes(',');
  
  let decimalStr: string;
  if (hasPeriod && !hasComma) {
    // English format: 1234567.50
    decimalStr = cleaned.replace('.', '');
  } else if (hasComma && !hasPeriod) {
    // French/Arabic format: 1234567,50
    decimalStr = cleaned.replace(',', '');
  } else if (hasPeriod && hasComma) {
    // Both separators - comma is decimal (French/Arabic), period is thousands
    decimalStr = cleaned.replace(/,/g, '').replace(/\./g, '');
  } else {
    // No decimal part - whole number (cents = 0, so multiply by 100)
    decimalStr = cleaned + '00';
  }
  
  return Number(decimalStr);
}

/**
 * Parse quantity string (for weighed items)
 * Quantities are stored in thousandths: 1.500 kg = 1500
 * @param value - String like "1.5"
 * @returns Quantity in thousandths
 */
export function parseQuantity(value: string): number {
  const cleaned = value.replace(/[^\d.]/g, '');
  const decimalIndex = cleaned.indexOf('.');
  
  if (decimalIndex === -1) {
    return Number(cleaned) * 1000;
  }
  
  const whole = cleaned.slice(0, decimalIndex) || '0';
  const fractional = cleaned.slice(decimalIndex + 1).padEnd(3, '0').slice(0, 3);
  
  return (Number(whole) || 0) * 1000 + (Number(fractional) || 0);
}

/**
 * Format quantity from thousandths to display string
 * @param milliQTY - Quantity in thousandths
 * @returns Formatted string like "1.500"
 */
export function formatQuantity(milliQTY: number): string {
  const absQty = Math.abs(milliQTY);
  const whole = Math.floor(absQty / 1000);
  const milli = absQty % 1000;
  const sign = milliQTY < 0 ? '-' : '';
  
  return `${sign}${whole}.${milli.toString().padStart(3, '0')}`;
}

/**
 * Format tax rate from basis points to percentage string
 * @param basisPoints - Tax rate in basis points (1900 = 19%)
 * @returns Formatted string like "19%"
 */
export function formatTaxRate(basisPoints: number): string {
  const percent = basisPoints / 100;
  return `${percent}%`;
}