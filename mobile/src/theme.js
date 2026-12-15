import React, { createContext, useContext, useMemo } from 'react';
import { useColorScheme } from 'react-native';

const palettes = {
  light: {
    paper: '#ECEFF2',
    surface: '#FFFFFF',
    ink: '#13202E',
    ink2: '#566576',
    line: '#D3DAE1',
    signal: '#F2900F',
    signalText: '#A85A00',
    onSignal: '#13202E',
    up: '#1F8A5B',
    down: '#C8363D',
    warn: '#9A6B00',
    net: {
      ipv4: '#2B6CB0',
      ipv6: '#1C9C8C',
      onion: '#7A4CC4',
      i2p: '#C23E78',
      cjdns: '#8C6D1F',
    },
    chart: [
      '#F2900F',
      '#2B6CB0',
      '#1C9C8C',
      '#7A4CC4',
      '#C23E78',
      '#8C6D1F',
      '#1F8A5B',
      '#9A6B00',
    ],
  },
  dark: {
    paper: '#0F1923',
    surface: '#172433',
    ink: '#E6ECF2',
    ink2: '#93A3B5',
    line: '#26374A',
    signal: '#F7A23B',
    signalText: '#F7A23B',
    onSignal: '#13202E',
    up: '#3CCB8A',
    down: '#FF6B70',
    warn: '#E3B341',
    net: {
      ipv4: '#5B9BE0',
      ipv6: '#3CC7B5',
      onion: '#A989F0',
      i2p: '#F07BAE',
      cjdns: '#D4B04A',
    },
    chart: [
      '#F7A23B',
      '#5B9BE0',
      '#3CC7B5',
      '#A989F0',
      '#F07BAE',
      '#D4B04A',
      '#3CCB8A',
      '#E3B341',
    ],
  },
};

const fonts = {
  regular: 'Barlow-Regular',
  medium: 'Barlow-Medium',
  semibold: 'Barlow-SemiBold',
  hero: 'BarlowCondensed-Bold',
  figure: 'BarlowSemiCondensed-SemiBold',
};

const spacing = {
  xs: 4,
  sm: 8,
  md: 12,
  lg: 20,
  xl: 32,
};

const radius = {
  tile: 10,
  list: 14,
  panel: 20,
  pill: 999,
};

const typography = {
  body: { fontFamily: fonts.regular, fontSize: 15, lineHeight: 22 },
  label: { fontFamily: fonts.medium, fontSize: 13, lineHeight: 18 },
  section: { fontFamily: fonts.semibold, fontSize: 17, lineHeight: 22 },
  title: { fontFamily: fonts.semibold, fontSize: 22, lineHeight: 28 },
  hero: {
    fontFamily: fonts.hero,
    fontSize: 60,
    lineHeight: 60,
    fontVariant: ['tabular-nums'],
  },
  stat: {
    fontFamily: fonts.figure,
    fontSize: 28,
    lineHeight: 32,
    fontVariant: ['tabular-nums'],
  },
  figure: {
    fontFamily: fonts.figure,
    fontSize: 17,
    lineHeight: 22,
    fontVariant: ['tabular-nums'],
  },
};

function makeTheme(scheme) {
  return {
    scheme,
    dark: scheme === 'dark',
    colors: palettes[scheme] || palettes.dark,
    fonts,
    spacing,
    radius,
    typography,
  };
}

const ThemeContext = createContext(makeTheme('dark'));

function ThemeProvider({ children }) {
  const scheme = useColorScheme();
  const theme = useMemo(
    () => makeTheme(scheme === 'light' ? 'light' : 'dark'),
    [scheme]
  );
  return (
    <ThemeContext.Provider value={theme}>{children}</ThemeContext.Provider>
  );
}

function useTheme() {
  return useContext(ThemeContext);
}

// Legacy exports: screens not yet migrated to useTheme() keep these old
// key names, mapped to the dark palette.
const dark = palettes.dark;

const colors = {
  bg: dark.paper,
  surface: dark.surface,
  surfaceAlt: dark.line,
  border: dark.line,
  text: dark.ink,
  textSecondary: dark.ink2,
  textMuted: dark.ink2,
  accent: dark.signal,
  accentText: dark.onSignal,
  success: dark.up,
  danger: dark.down,
  warning: dark.warn,
  info: dark.net.ipv4,
  ipv4: dark.net.ipv4,
  ipv6: dark.net.ipv6,
  tor: dark.net.onion,
  i2p: dark.net.i2p,
  cjdns: dark.net.cjdns,
  chart: dark.chart,
};

const card = {
  backgroundColor: colors.surface,
  borderRadius: radius.panel,
  padding: spacing.lg,
  borderWidth: 1,
  borderColor: colors.border,
};

export {
  palettes,
  fonts,
  spacing,
  radius,
  typography,
  makeTheme,
  ThemeContext,
  ThemeProvider,
  useTheme,
  colors,
  card,
};