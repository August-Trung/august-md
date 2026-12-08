import 'vuetify/styles'
import '@mdi/font/css/materialdesignicons.css'
import { createVuetify, type ThemeDefinition } from 'vuetify'

const augustDark: ThemeDefinition = {
  dark: true,
  colors: {
    background: '#0F1117',
    surface: '#161922',
    'surface-variant': '#1E222E',
    primary: '#FF6B35',
    secondary: '#4ECDC4',
    error: '#FF4757',
    warning: '#FFA502',
    info: '#5C7CFA',
    success: '#2ED573',
    'on-background': '#E6E8EE',
    'on-surface': '#E6E8EE',
  },
}

const augustLight: ThemeDefinition = {
  dark: false,
  colors: {
    background: '#FAFAFA',
    surface: '#FFFFFF',
    'surface-variant': '#F1F3F6',
    primary: '#E85A2A',
    secondary: '#0D9488',
    error: '#DC2626',
    warning: '#D97706',
    info: '#2563EB',
    success: '#16A34A',
    'on-background': '#1E2430',
    'on-surface': '#1E2430',
  },
}

const githubLight: ThemeDefinition = {
  dark: false,
  colors: {
    background: '#FFFFFF',
    surface: '#F6F8FA',
    'surface-variant': '#EAEEF2',
    primary: '#0969DA',
    secondary: '#1F883D',
    error: '#CF222E',
    warning: '#9A6700',
    info: '#0969DA',
    success: '#1A7F37',
    'on-background': '#1F2328',
    'on-surface': '#1F2328',
  },
}

const sepia: ThemeDefinition = {
  dark: false,
  colors: {
    background: '#F4ECD8',
    surface: '#EDE2C8',
    'surface-variant': '#E3D4B4',
    primary: '#B45309',
    secondary: '#3F6212',
    error: '#B91C1C',
    warning: '#B45309',
    info: '#1D4ED8',
    success: '#15803D',
    'on-background': '#3B2E1E',
    'on-surface': '#3B2E1E',
  },
}

export const vuetify = createVuetify({
  theme: {
    defaultTheme: 'augustDark',
    themes: {
      augustDark,
      augustLight,
      githubLight,
      sepia,
    },
  },
  defaults: {
    VBtn: {
      variant: 'text',
      density: 'comfortable',
    },
    VTooltip: {
      openDelay: 350,
    },
  },
})
