import { useTranslation } from 'react-i18next';
import { SalesScreen } from '@/features/sales/Screen';

function App(): JSX.Element {
  const { i18n } = useTranslation();
  
  // Set document direction based on language
  const lang = i18n.language || 'ar';
  
  return (
    <div lang={lang} dir={lang === 'ar' ? 'rtl' : 'ltr'}>
      <SalesScreen />
    </div>
  );
}

export default App;