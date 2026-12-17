// Locale-aware number formatting: every user-facing number/percentage goes
// through these so the phone's locale decides separators and grouping.
const integerFormat = new Intl.NumberFormat(undefined, { maximumFractionDigits: 0 });

export const formatNumber = (n) => {
  if (n === null || n === undefined) return '—';
  const num = Number(n);
  if (!Number.isFinite(num)) return '—';
  return integerFormat.format(num);
};

export const formatPct = (n, decimals = 1) => {
  if (n === null || n === undefined) return '—';
  const num = Number(n);
  if (!Number.isFinite(num)) return '—';
  const pctFormat = new Intl.NumberFormat(undefined, {
    style: 'percent',
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals,
  });
  return pctFormat.format(num / 100);
};

export const formatDelta = (n) => {
  if (n === null || n === undefined) return '—';
  const num = Number(n);
  if (!Number.isFinite(num)) return '—';
  const formatted = formatNumber(Math.abs(num));
  if (num > 0) return `+${formatted}`;
  if (num < 0) return `−${formatted}`;
  return '0';
};

const SOFTWARE_NAMES = {
    satoshi: 'Bitcoin Core',
    knots: 'Bitcoin Knots',
};

// "/Satoshi:30.0.0/" -> "Bitcoin Core 30.0.0", "/Knots:0.21.1/" -> "Bitcoin Knots 0.21.1"
export const parseSoft = (soft) => {
    if (typeof soft !== 'string' || soft.length === 0) return null;
    const segments = soft
        .split('/')
        .filter(Boolean)
        .map((segment) => {
            const match = segment.match(/^([A-Za-z][A-Za-z0-9_-]*)(?::([^/]*))?$/);
            return match ? { name: match[1], version: (match[2] || '').trim() } : null;
        })
        .filter(Boolean);
    if (segments.length === 0) return null;
    // Knots nodes advertise a multi-segment user agent like
    // "/Satoshi:29.3.0/Knots:20260507/"; the Satoshi version is the meaningful one.
    const knots = segments.find((segment) => segment.name.toLowerCase() === 'knots');
    if (knots) {
        const satoshi = segments.find((segment) => segment.name.toLowerCase() === 'satoshi');
        const version = (satoshi && satoshi.version) || knots.version;
        return version ? `Bitcoin Knots ${version}` : 'Bitcoin Knots';
    }
    if (segments.length > 1) return null;
    const { name, version } = segments[0];
    const displayName = SOFTWARE_NAMES[name.toLowerCase()] || name;
    return version ? `${displayName} ${version}` : displayName;
};

export const timeAgo = (dateString) => {
  if (!dateString) return 'Unknown';
  const date = new Date(dateString);
  if (Number.isNaN(date.getTime())) return 'Unknown';
  const seconds = Math.max(0, Math.floor((Date.now() - date.getTime()) / 1000));
  if (seconds < 60) return 'just now';
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours} h ago`;
  const days = Math.floor(hours / 24);
  if (days < 30) return `${days} d ago`;
  return `${Math.floor(days / 30)} mo ago`;
};