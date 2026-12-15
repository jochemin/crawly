import React, { useMemo } from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { useTheme } from '../theme';

const ProtocolDistribution = ({ data }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);

  const total = data.ipv4 + data.ipv6 + data.tor + data.i2p;
  const entries = [
    { label: 'IPv4', value: data.ipv4, color: theme.colors.net.ipv4 },
    { label: 'IPv6', value: data.ipv6, color: theme.colors.net.ipv6 },
    { label: 'Tor', value: data.tor, color: theme.colors.net.onion },
    { label: 'I2P', value: data.i2p, color: theme.colors.net.i2p },
  ];
  const pct = (value) => (total > 0 ? `${Math.round((value / total) * 100)}%` : '0%');

  return (
    <View>
      <View
        style={styles.bar}
        accessible
        accessibilityRole="image"
        accessibilityLabel={`Protocol distribution: ${entries
          .map((entry) => `${entry.label} ${pct(entry.value)}`)
          .join(', ')}`}
      >
        {total > 0 &&
          entries.map(
            (entry) =>
              entry.value > 0 && (
                <View
                  key={entry.label}
                  style={{
                    width: `${(entry.value / total) * 100}%`,
                    backgroundColor: entry.color,
                  }}
                />
              )
          )}
      </View>
      <View style={styles.legend}>
        {entries.map((entry) => (
          <View key={entry.label} style={styles.legendItem}>
            <View style={[styles.legendDot, { backgroundColor: entry.color }]} />
            <Text style={styles.legendText}>
              {entry.label} {pct(entry.value)}
            </Text>
          </View>
        ))}
      </View>
    </View>
  );
};

const makeStyles = (theme) =>
  StyleSheet.create({
    bar: {
      flexDirection: 'row',
      height: 10,
      borderRadius: 5,
      overflow: 'hidden',
      backgroundColor: theme.colors.line,
    },
    legend: {
      flexDirection: 'row',
      flexWrap: 'wrap',
      gap: theme.spacing.md,
      marginTop: theme.spacing.md,
    },
    legendItem: {
      flexDirection: 'row',
      alignItems: 'center',
      gap: theme.spacing.xs,
    },
    legendDot: {
      width: 8,
      height: 8,
      borderRadius: 4,
    },
    legendText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      fontVariant: ['tabular-nums'],
    },
  });

export default React.memo(ProtocolDistribution);