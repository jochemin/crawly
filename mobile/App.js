import React from 'react';
import { View, Text, Image } from 'react-native';
import { NavigationContainer, DarkTheme } from '@react-navigation/native';
import { createStackNavigator } from '@react-navigation/stack';
import DashboardScreen from './src/screens/DashboardScreen';
import { StatusBar } from 'expo-status-bar';

import NodeListScreen from './src/screens/NodeListScreen';
import NodeDetailScreen from './src/screens/NodeDetailScreen';
import CheckNodeScreen from './src/screens/CheckNodeScreen';
import { colors, typography } from './src/theme';

const Stack = createStackNavigator();

const navTheme = {
  ...DarkTheme,
  colors: {
    ...DarkTheme.colors,
    background: colors.bg,
    card: colors.surface,
    text: colors.text,
    primary: colors.accent,
    border: colors.border,
  },
};

export default function App() {
  return (
    <NavigationContainer theme={navTheme}>
      <StatusBar style="light" />
      <Stack.Navigator
        initialRouteName="Dashboard"
        screenOptions={{
          headerStyle: {
            backgroundColor: colors.surface,
          },
          headerTintColor: colors.text,
          headerTitleStyle: {
            ...typography.h3,
          },
        }}
      >
        <Stack.Screen
          name="Dashboard"
          component={DashboardScreen}
          options={{
            headerShown: false
          }}
        />
        <Stack.Screen name="NodeList" component={NodeListScreen} options={{ title: 'Nodes' }} />
        <Stack.Screen name="NodeDetail" component={NodeDetailScreen} options={{ title: 'Node Details' }} />
        <Stack.Screen name="CheckNode" component={CheckNodeScreen} options={{ title: 'Check Node' }} />
      </Stack.Navigator>
    </NavigationContainer>
  );
}
