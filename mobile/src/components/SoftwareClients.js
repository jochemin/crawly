import React, { useMemo } from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { useTheme } from '../theme';

const SoftwareClients = ({ data }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);

  if (!data || data.length === 0) return null;

  const maxCount = data[0]?.node_count || 1;

  const getClientColor = (client) => {
    const name = (client || '').toLowerCase();
    if (name.includes('satoshi')) return theme.colors.signal;
    if (name.includes('knots')) return theme.colors.chart[1];
    if (name.includes('btcd')) return theme.colors.net.onion;
    if (name.includes('bch')) return theme.colors.net.i2p;
    return theme.colors.ink2;
  };

  const formatClientName = (name) => {
    if (!name) return 'Unknown';
    // Truncar nombres muy largos
    if (name.length > 35) {
      return name.substring(0, 32) + '...';
    }
    return name;
  };

  return (
    <View style={styles.card}>
      <Text style={styles.title} maxFontSizeMultiplier={1.4}>Top 10 clients</Text>

      {data.slice(0, 10).map((item, index) => {
        const percentage = (item.node_count / maxCount) * 100;
        const color = getClientColor(item.soft);
        return (
          <View key={item.soft || `client-${index}`} style={styles.row}>
            <View style={styles.rankContainer}>
              <Text style={styles.rank}>{index + 1}</Text>
            </View>

            <View style={styles.info}>
              <View style={styles.header}>
                <Text
                  style={styles.clientName}
                  numberOfLines={1}
                  ellipsizeMode="tail"
                >
                  {formatClientName(item.soft)}
                </Text>
                <Text style={styles.count}>{item.node_count?.toLocaleString()}</Text>
              </View>

              <View style={styles.barBackground}>
                <View
                  style={[
                    styles.barFill,
                    { width: `${percentage}%`, backgroundColor: color },
                  ]}
                />
              </View>
            </View>
          </View>
        );
      })}
    </View>
  );
};

const makeStyles = (theme) =>
  StyleSheet.create({
    card: {
      backgroundColor: theme.colors.surface,
      borderRadius: theme.radius.panel,
      borderWidth: 1,
      borderColor: theme.colors.line,
      padding: theme.spacing.lg,
      marginVertical: theme.spacing.sm,
    },
    title: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginBottom: theme.spacing.md,
    },
    row: {
      flexDirection: 'row',
      alignItems: 'center',
      marginBottom: theme.spacing.md,
    },
    rankContainer: {
      width: 24,
      alignItems: 'center',
    },
    rank: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      fontVariant: ['tabular-nums'],
    },
    info: {
      flex: 1,
    },
    header: {
      flexDirection: 'row',
      justifyContent: 'space-between',
      alignItems: 'center',
      marginBottom: theme.spacing.xs,
    },
    clientName: {
      fontFamily: theme.fonts.medium,
      fontSize: 13,
      lineHeight: 18,
      color: theme.colors.ink,
      flex: 1,
      marginRight: theme.spacing.sm,
    },
    count: {
      fontFamily: theme.fonts.figure,
      fontSize: 13,
      lineHeight: 18,
      fontVariant: ['tabular-nums'],
      color: theme.colors.ink,
      minWidth: 50,
      textAlign: 'right',
    },
    barBackground: {
      height: 4,
      backgroundColor: theme.colors.line,
      borderRadius: 2,
      overflow: 'hidden',
    },
    barFill: {
      height: '100%',
      borderRadius: 2,
    },
  });

export default React.memo(SoftwareClients);