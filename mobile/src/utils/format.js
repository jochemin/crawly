export const formatNumber = (n) => {
  if (n === null || n === undefined) return '—';
  return n.toLocaleString();
};

export const formatPct = (n, decimals = 1) => {
  if (n === null || n === undefined) return '—';
  return `${n.toFixed(decimals)}%`;
};

export const formatDelta = (n) => {
  if (n === null || n === undefined) return '—';
  const formatted = Math.abs(n).toLocaleString();
  if (n > 0) return `+${formatted}`;
  if (n < 0) return `−${formatted}`;
  return '0';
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