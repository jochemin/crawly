import React from 'react';
import { View, Text, Image } from 'react-native';
import { NavigationContainer } from '@react-navigation/native';
import { createStackNavigator } from '@react-navigation/stack';
import DashboardScreen from './src/screens/DashboardScreenPremium';
import { StatusBar } from 'expo-status-bar';

import NodeListScreen from './src/screens/NodeListScreen';
import NodeDetailScreen from './src/screens/NodeDetailScreen';
import CheckNodeScreen from './src/screens/CheckNodeScreen';

const Stack = createStackNavigator();

export default function App() {
  return (
    <NavigationContainer>
      <StatusBar style="auto" />
      <Stack.Navigator
        initialRouteName="Dashboard"
        screenOptions={{
          headerStyle: {
            backgroundColor: '#2C2C2C',
          },
          headerTintColor: '#fff',
          headerTitleStyle: {
            fontWeight: 'bold',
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
