import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/button';

function App(): JSX.Element {
  const { i18n } = useTranslation();

  const languages = [
    { code: 'ar', label: 'العربية' },
    { code: 'fr', label: 'Français' },
    { code: 'en', label: 'English' },
  ];

  const changeLanguage = (lang: string): void => {
    i18n.changeLanguage(lang);
  };

  return (
    <div className="min-h-screen bg-background font-sans text-foreground">
      {/* Header with language switcher */}
      <header className="flex justify-between items-center p-4 border-b">
        <h1 className="text-xl font-bold">POS الواجهة النقطية</h1>
        <div className="flex gap-2">
          {languages.map((lang) => (
            <Button
              key={lang.code}
              variant={i18n.language === lang.code ? 'default' : 'outline'}
              size="sm"
              onClick={() => changeLanguage(lang.code)}
            >
              {lang.label}
            </Button>
          ))}
        </div>
      </header>

      {/* Main content */}
      <main className="flex-1 p-6">
        <div className="max-w-md mx-auto">
          <h2 className="text-2xl font-bold mb-4">معرض الواجهة النقطية</h2>

          <div className="bg-card p-4 rounded-lg shadow">
            <p className="mb-2">
              Lait Candia 1L (UHT) - 1.500 kg × 380.00 د.ج
            </p>
            <p className="text-3xl font-bold">المجموع الكلي: 475 د.ج</p>
          </div>

          <div className="mt-6">
            <h3 className="font-semibold mb-2">اختبار النصوص المتعددة اللغات</h3>
            <ul className="list-disc list-inside space-y-1 text-sm">
              <li>العربية - مرحباً بالعالم</li>
              <li>Français - Bonjour le monde</li>
              <li>English - Hello world</li>
            </ul>
          </div>
        </div>
      </main>
    </div>
  );
}

export default App;