import React from 'react';
import { View, Text, StyleSheet, TouchableOpacity } from 'react-native';

const TimeFilter = ({ value, onChange }) => {
  const options = [
    { key: '24h', label: '24H' },
    { key: '1w', label: '1W' },
    { key: '1m', label: '1M' },
    { key: '1y', label: '1Y' },
    { key: 'all', label: 'ALL' },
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
        >
          <Text style={[
            styles.text,
            value === option.key && styles.textActive
          ]]}>
            {option.label}
          </Text>
        </TouchableOpacity>
      ))}
    </View>
  );
};

const styles = StyleSheet.create({
  container: {
    flexDirection: 'row',
    backgroundColor: '#1F4068',
    borderRadius: 12,
    padding: 4,
    marginHorizontal: 16,
    marginVertical: 12,
  },
  button: {
    flex: 1,
    paddingVertical: 8,
    paddingHorizontal: 12,
    borderRadius: 8,
    alignItems: 'center',
  },
  buttonActive: {
    backgroundColor: '#F7931A',
  },
  text: {
    color: '#888',
    fontWeight: '600',
    fontSize: 12,
  },
  textActive: {
    color: '#FFF',
  },
});

export default TimeFilter;
