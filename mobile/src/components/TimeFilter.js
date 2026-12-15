import React, { useMemo } from 'react';
import { View, Text, StyleSheet, TouchableOpacity } from 'react-native';
import { useTheme } from '../theme';

// minHeight 36 + 4pt hitSlop top/bottom => touch target >= 44dp
const HIT_SLOP = { top: 4, bottom: 4, left: 2, right: 2 };

const TimeFilter = ({ value, onChange }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);

  const options = [
    { key: '24h', label: '24h' },
    { key: '1w', label: '1w' },
    { key: '1m', label: '1m' },
    { key: '1y', label: '1y' },
    { key: 'all', label: 'All' },
  ];

  return (
    <View style={styles.container}>
      {options.map((option) => (
        <TouchableOpacity
          key={option.key}
          style={[
            styles.button,
            value === option.key && styles.buttonActive
          ]}
          onPress={() => onChange(option.key)}
          hitSlop={HIT_SLOP}
          accessibilityRole="button"
          accessibilityLabel={option.label}
          accessibilityState={{ selected: value === option.key }}
        >
          <Text style={[
            styles.text,
            value === option.key && styles.textActive
          ]}>
            {option.label}
          </Text>
        </TouchableOpacity>
      ))}
    </View>
  );
};

const makeStyles = (theme) =>
  StyleSheet.create({
    container: {
      flexDirection: 'row',
      flexWrap: 'wrap',
      gap: theme.spacing.sm,
      marginVertical: theme.spacing.md,
    },
    button: {
      minHeight: 36,
      paddingVertical: theme.spacing.sm,
      paddingHorizontal: theme.spacing.md,
      borderRadius: theme.radius.pill,
      borderWidth: 1,
      borderColor: theme.colors.line,
      alignItems: 'center',
      justifyContent: 'center',
    },
    buttonActive: {
      backgroundColor: theme.colors.ink,
      borderColor: theme.colors.ink,
    },
    text: {
      ...theme.typography.label,
      color: theme.colors.ink2,
    },
    textActive: {
      color: theme.colors.paper,
    },
  });

export default TimeFilter;