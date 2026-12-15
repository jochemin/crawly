const colors = {
  bg: '#0D1117',
  surface: '#161B26',
  surfaceAlt: '#1E2636',
  border: '#2A3447',
  text: '#F2F4F8',
  textSecondary: '#AEB7C6',
  textMuted: '#8A94A6',
  accent: '#F7931A',
  accentText: '#0D1117',
  success: '#3FB950',
  danger: '#F85149',
  warning: '#D29922',
  info: '#58A6FF',
  chart: [
    '#F7931A',
    '#58A6FF',
    '#3FB950',
    '#BC8CFF',
    '#F85149',
    '#39C5CF',
    '#D29922',
    '#FF7EB6',
  ],
  ipv4: '#58A6FF',
  ipv6: '#BC8CFF',
  tor: '#7D56F4',
  i2p: '#F85149',
  cjdns: '#39C5CF',
};

const spacing = {
  xs: 4,
  sm: 8,
  md: 12,
  lg: 16,
  xl: 24,
  xxl: 32,
};

const radius = {
  sm: 8,
  md: 12,
  lg: 16,
  pill: 999,
};

const typography = {
  h1: { fontSize: 28, fontWeight: '800' },
  h2: { fontSize: 20, fontWeight: '700' },
  h3: { fontSize: 16, fontWeight: '700' },
  body: { fontSize: 15 },
  caption: { fontSize: 12 },
  number: { fontVariant: ['tabular-nums'], fontWeight: '800' },
};

const card = {
  backgroundColor: colors.surface,
  borderRadius: radius.lg,
  padding: spacing.lg,
  borderWidth: 1,
  borderColor: colors.border,
};

export { colors, spacing, radius, typography, card };