import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';

// Translation resources
const resources = {
  ar: {
    translation: {
      app: {
        title: 'POS Arabic Title',
        welcome: 'Welcome Arabic',
        total: 'Total Arabic',
      },
      home: {
        title: 'Home Arabic',
        search: 'Search Arabic',
        scan: 'Scan Arabic',
      },
    },
  },
  fr: {
    translation: {
      app: {
        title: 'POS interface',
        welcome: 'Bienvenue',
        total: 'Total',
      },
      home: {
        title: 'Accueil',
        search: 'Rechercher',
        scan: 'Scanner',
      },
    },
  },
  en: {
    translation: {
      app: {
        title: 'POS Interface',
        welcome: 'Welcome',
        total: 'Total',
      },
      home: {
        title: 'Home',
        search: 'Search',
        scan: 'Scan',
      },
    },
  },
};

i18n.use(initReactI18next).init({
  resources,
  lng: 'ar',
  fallbackLng: 'ar',
  interpolation: {
    escapeValue: false,
  },
});

export default i18n;