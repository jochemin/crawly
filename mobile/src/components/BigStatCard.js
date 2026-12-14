import React from 'react';
import { View, Text, StyleSheet } from 'react-native';

const BigStatCard = ({ title, value, change, changeLabel, color = '#F7931A' }) => {
  const hasChange = change !== undefined && change !== null;
  const isZero = hasChange && change === 0;
  const isNegative = hasChange && change < 0;
  // Formato compacto: sin separadores de miles para números grandes
  const formattedValue = value?.toString() || '0';

  return (
    <View style={[styles.card, { borderLeftColor: color }]}>
      <Text style={styles.title} numberOfLines={1} adjustsFontSizeToFit={true}>{title}</Text>
      <Text style={styles.value} numberOfLines={1} adjustsFontSizeToFit={true}>{formattedValue}</Text>
      {hasChange && (
        <View style={styles.changeContainer}>
          <Text style={[
            styles.change,
            isZero ? styles.zeroChange : (isNegative ? styles.negative : styles.positive)
          ]} numberOfLines={1} adjustsFontSizeToFit={true}>
            {isZero ? '0' : `${isNegative ? '↓' : '↑'} ${Math.abs(change).toLocaleString()}`}
          </Text>
          <Text style={styles.changeLabel} numberOfLines={1} adjustsFontSizeToFit={true}>{changeLabel}</Text>
        </View>
      )}
    </View>
  );
};

const styles = StyleSheet.create({
  card: {
    backgroundColor: '#1F4068',
    borderRadius: 16,
    paddingVertical: 20,
    paddingHorizontal: 12,
    margin: 8,
    flex: 1,
    borderLeftWidth: 4,
    elevation: 4,
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.3,
    shadowRadius: 4,
    minHeight: 120,
    justifyContent: 'center',
  },
  title: {
    color: '#888',
    fontSize: 12,
    fontWeight: '600',
    textTransform: 'uppercase',
    letterSpacing: 1,
    marginBottom: 8,
  },
  value: {
    color: '#FFF',
    fontSize: 28,
    fontWeight: 'bold',
    marginBottom: 8,
  },
  changeContainer: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  change: {
    fontSize: 14,
    fontWeight: '600',
    marginRight: 4,
  },
  positive: {
    color: '#4CAF50',
  },
  negative: {
    color: '#E74C3C',
  },
  zeroChange: {
    color: '#888',
  },
  changeLabel: {
    color: '#666',
    fontSize: 12,
  },
});

export default BigStatCard;
