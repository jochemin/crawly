import React from 'react';
import { NavigationContainer, DarkTheme } from '@react-navigation/native';
import { createBottomTabNavigator } from '@react-navigation/bottom-tabs';
import { createStackNavigator } from '@react-navigation/stack';
import { Ionicons } from '@expo/vector-icons';
import { StatusBar } from 'expo-status-bar';

import DashboardScreen from './src/screens/DashboardScreen';
import NodeListScreen from './src/screens/NodeListScreen';
import NodeDetailScreen from './src/screens/NodeDetailScreen';
import CheckNodeScreen from './src/screens/CheckNodeScreen';
import DecentralizationScreen from './src/screens/DecentralizationScreen';
import SoftwareScreen from './src/screens/SoftwareScreen';
import MyNodesScreen from './src/screens/MyNodesScreen';
import { FavoritesProvider } from './src/services/FavoritesContext';
import { colors, typography } from './src/theme';

const Stack = createStackNavigator();
const Tab = createBottomTabNavigator();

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

const stackScreenOptions = {
  headerStyle: {
    backgroundColor: colors.surface,
  },
  headerTintColor: colors.text,
  headerTitleStyle: {
    ...typography.h3,
  },
};

function NetworkStack() {
  return (
    <Stack.Navigator
      initialRouteName="Dashboard"
      screenOptions={stackScreenOptions}
    >
      <Stack.Screen
        name="Dashboard"
        component={DashboardScreen}
        options={{
          headerShown: false
        }}
      />
      <Stack.Screen name="CheckNode" component={CheckNodeScreen} options={{ title: 'Check Node' }} />
      <Stack.Screen name="NodeDetail" component={NodeDetailScreen} options={{ title: 'Node Details' }} />
    </Stack.Navigator>
  );
}

function ExploreStack() {
  return (
    <Stack.Navigator
      initialRouteName="NodeList"
      screenOptions={stackScreenOptions}
    >
      <Stack.Screen name="NodeList" component={NodeListScreen} options={{ title: 'Nodes' }} />
      <Stack.Screen name="NodeDetail" component={NodeDetailScreen} options={{ title: 'Node Details' }} />
    </Stack.Navigator>
  );
}

function SoftwareStack() {
  return (
    <Stack.Navigator
      initialRouteName="Software"
      screenOptions={stackScreenOptions}
    >
      <Stack.Screen name="Software" component={SoftwareScreen} options={{ title: 'Software' }} />
    </Stack.Navigator>
  );
}

function DecentralizationStack() {
  return (
    <Stack.Navigator
      initialRouteName="Decentralization"
      screenOptions={stackScreenOptions}
    >
      <Stack.Screen name="Decentralization" component={DecentralizationScreen} options={{ title: 'Decentralization' }} />
    </Stack.Navigator>
  );
}

function MyNodesStack() {
  return (
    <Stack.Navigator
      initialRouteName="MyNodes"
      screenOptions={stackScreenOptions}
    >
      <Stack.Screen name="MyNodes" component={MyNodesScreen} options={{ title: 'My Nodes' }} />
      <Stack.Screen name="NodeDetail" component={NodeDetailScreen} options={{ title: 'Node Details' }} />
      <Stack.Screen name="CheckNode" component={CheckNodeScreen} options={{ title: 'Check Node' }} />
    </Stack.Navigator>
  );
}

export default function App() {
  return (
    <FavoritesProvider>
      <NavigationContainer theme={navTheme}>
        <StatusBar style="light" />
        <Tab.Navigator
          screenOptions={{
            headerShown: false,
            tabBarStyle: {
              backgroundColor: colors.surface,
              borderTopWidth: 1,
              borderTopColor: colors.border,
            },
            tabBarActiveTintColor: colors.accent,
            tabBarInactiveTintColor: colors.textMuted,
            tabBarLabelStyle: {
              ...typography.caption,
            },
            tabBarShowLabel: true,
          }}
        >
          <Tab.Screen
            name="Network"
            component={NetworkStack}
            options={{
              title: 'Network',
              tabBarIcon: ({ focused, color, size }) => (
                <Ionicons name={focused ? 'pulse' : 'pulse-outline'} size={size} color={color} />
              ),
            }}
          />
          <Tab.Screen
            name="Software"
            component={SoftwareStack}
            options={{
              title: 'Software',
              tabBarIcon: ({ focused, color, size }) => (
                <Ionicons name={focused ? 'code-slash' : 'code-slash-outline'} size={size} color={color} />
              ),
            }}
          />
          <Tab.Screen
            name="Explore"
            component={ExploreStack}
            options={{
              title: 'Explore',
              tabBarIcon: ({ focused, color, size }) => (
                <Ionicons name={focused ? 'search' : 'search-outline'} size={size} color={color} />
              ),
            }}
          />
          <Tab.Screen
            name="Decentralization"
            component={DecentralizationStack}
            options={{
              title: 'Map',
              tabBarIcon: ({ focused, color, size }) => (
                <Ionicons name={focused ? 'earth' : 'earth-outline'} size={size} color={color} />
              ),
            }}
          />
          <Tab.Screen
            name="My Nodes"
            component={MyNodesStack}
            options={{
              title: 'My Nodes',
              tabBarIcon: ({ focused, color, size }) => (
                <Ionicons name={focused ? 'star' : 'star-outline'} size={size} color={color} />
              ),
            }}
          />
        </Tab.Navigator>
      </NavigationContainer>
    </FavoritesProvider>
  );
}