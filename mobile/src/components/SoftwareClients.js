import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { colors, spacing, radius, typography, card } from '../theme';

const SoftwareClients = ({ data }) => {
  if (!data || data.length === 0) return null;
  
  const maxCount = data[0]?.node_count || 1;
  
  const getClientColor = (client) => {
    const name = (client || '').toLowerCase();
    if (name.includes('satoshi')) return colors.accent;
    if (name.includes('knots')) return colors.success;
    if (name.includes('btcd')) return colors.tor;
    if (name.includes('bch')) return colors.info;
    return colors.textMuted;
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
      <Text style={styles.title} maxFontSizeMultiplier={1.4}>Top 10 Clients</Text>

      {data.slice(0, 10).map((item, index) => {
        const percentage = (item.node_count / maxCount) * 100;
        return (
          <View key={item.soft || `client-${index}`} style={styles.row}>
            <View style={styles.rankContainer}>
              <Text style={styles.rank}>#{index + 1}</Text>
            </View>
            
            <View style={styles.info}>
              <View style={styles.header}>
                <Text 
                  style={[styles.clientName, { color: getClientColor(item.soft) }]}
                  numberOfLines={1}
                  ellipsizeMode="tail"
                >
                  {formatClientName(item.soft)}
                </Text>
                <Text style={styles.count}>{item.node_count?.toLocaleString()}</Text>
              </View>
              
              <View style={styles.barBackground}>
                <View 
                  style={[styles.barFill, { width: `${percentage}%` }]} 
                />
              </View>
            </View>
          </View>
        );
      })}
    </View>
  );
};

const styles = StyleSheet.create({
  card: {
    ...card,
    padding: spacing.xl,
    margin: spacing.lg,
    elevation: 4,
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.3,
    shadowRadius: 4,
  },
  title: {
    ...typography.h2,
    color: colors.text,
    marginBottom: spacing.lg,
  },
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    marginBottom: spacing.md,
  },
  rankContainer: {
    width: 30,
    alignItems: 'center',
  },
  rank: {
    ...typography.caption,
    color: colors.textMuted,
    fontWeight: 'bold',
  },
  info: {
    flex: 1,
  },
  header: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginBottom: 6,
  },
  clientName: {
    fontSize: 13,
    fontWeight: '600',
    flex: 1,
    marginRight: spacing.sm,
  },
  count: {
    color: colors.text,
    fontSize: 14,
    fontWeight: 'bold',
    minWidth: 50,
    textAlign: 'right',
  },
  barBackground: {
    height: 6,
    backgroundColor: colors.border,
    borderRadius: 3,
    overflow: 'hidden',
  },
  barFill: {
    height: '100%',
    backgroundColor: colors.accent,
    borderRadius: 3,
  },
});

export default React.memo(SoftwareClients);
