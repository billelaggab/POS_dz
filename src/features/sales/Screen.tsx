import React, { useState, useCallback, KeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Badge } from '@/components/ui/badge';
import { useCartStore } from './store';
import { formatMoney, formatQuantity, formatTaxRate } from '@/lib/format';

interface Product {
  id: string;
  name: string;
  barCode: string;
  unitId: string;
  unitName: string;
  sellingPrice: number; // in centimes
  taxRate: number; // in basis points
  isWeighted: boolean;
}

// Mock products for demonstration
const mockProducts: Product[] = [
  { id: '1', name: 'خبز ذرة', barCode: '12345678901', unitId: '1', unitName: 'حبة', sellingPrice: 50, taxRate: 1900, isWeighted: false },
  { id: '2', name: 'زيت الزيتون', barCode: '23456789012', unitId: '2', unitName: 'لتر', sellingPrice: 1500, taxRate: 1900, isWeighted: true },
  { id: '3', name: 'سكر', barCode: '34567890123', unitId: '1', unitName: 'كغ', sellingPrice: 800, taxRate: 1900, isWeighted: true },
  { id: '4', name: 'شاي أخضر', barCode: '45678901234', unitId: '1', unitName: 'عبوة', sellingPrice: 250, taxRate: 1900, isWeighted: false },
  { id: '5', name: 'لبن زبادي', barCode: '56789012345', unitId: '1', unitName: 'عبوة 500ml', sellingPrice: 400, taxRate: 1900, isWeighted: false },
];

export function SalesScreen(): React.ReactElement {
  const { t, i18n } = useTranslation();
  const { items, addItem, getTotal, getTotalWithTax, getTaxTotal, removeItem } = useCartStore();
  const [searchTerm, setSearchTerm] = useState('');
  
  const filteredProducts = mockProducts.filter(p =>
    p.name.toLowerCase().includes(searchTerm.toLowerCase()) ||
    p.barCode.includes(searchTerm)
  );
  
  const handleAddProduct = useCallback((product: Product) => {
    const quantity = product.isWeighted ? 1000 : 1000; // Default: 1kg or 1 piece
    addItem({
      productId: product.id,
      name: product.name,
      quantity,
      unitPrice: product.sellingPrice,
      taxRate: product.taxRate,
      unitName: product.unitName
    });
  }, [addItem]);
  
  const handleScanBarcode = useCallback((): void => {
    const barcode = prompt(t('sales.scanBarcode'));
    if (barcode) {
      const product = mockProducts.find(p => p.barCode === barcode);
      if (product) {
        const quantity = product.isWeighted ? 1000 : 1000;
        addItem({
          productId: product.id,
          name: product.name,
          quantity,
          unitPrice: product.sellingPrice,
          taxRate: product.taxRate,
          unitName: product.unitName
        });
      }
    }
  }, [addItem, t]);
  
  // Keyboard shortcuts handler
  const handleKeyDown = useCallback((e: KeyboardEvent): void => {
    // F1 - Scan barcode
    if (e.key === 'F1') {
      e.preventDefault();
      handleScanBarcode();
    }
    // Escape - Clear search
    if (e.key === 'Escape') {
      setSearchTerm('');
    }
    // F10 - Pay cash
    if (e.key === 'F10') {
      e.preventDefault();
      // Trigger cash payment
      const cashButton = document.querySelector('[data-cash-payment]');
      cashButton?.dispatchEvent(new MouseEvent('click'));
    }
    // F11 - Card payment
    if (e.key === 'F11') {
      e.preventDefault();
      // Trigger card payment
      const cardButton = document.querySelector('[data-card-payment]');
      cardButton?.dispatchEvent(new MouseEvent('click'));
    }
  }, [handleScanBarcode]);
  
  // Attach global keyboard listener
  React.useEffect(() => {
    document.addEventListener('keydown', handleKeyDown as unknown as EventListener);
    return (): void => document.removeEventListener('keydown', handleKeyDown as unknown as EventListener);
  }, [handleKeyDown]);
  
  return (
    <div className="flex flex-col md:flex-row h-screen bg-background">
      {/* Left Side - Products */}
      <div className="flex-1 flex flex-col">
        {/* Header */}
        <header className="flex justify-between items-center p-4 border-b bg-card">
          <h1 className="text-xl font-bold">{t('sales.title', 'البيع')}</h1>
          <div className="flex gap-2">
            <Button 
              variant="outline" 
              size="sm"
              onClick={handleScanBarcode}
            >
              {t('sales.scanBarcode', 'مسح الباركود')}
            </Button>
          </div>
        </header>
        
        {/* Search */}
        <div className="p-4 border-b">
          <Input
            type="text"
            placeholder={t('sales.searchProducts', 'ابحث عن منتج...') as string}
            value={searchTerm}
            onKeyDown={(e: KeyboardEvent<HTMLInputElement>) => e.key === 'Escape' && setSearchTerm('')}
            onChange={(e) => setSearchTerm(e.target.value)}
          />
        </div>
        
        {/* Products Grid */}
        <div className="flex-1 overflow-y-auto p-4 grid grid-cols-2 md:grid-cols-3 gap-4 content-start auto-rows-min">
          {filteredProducts.length === 0 ? (
            <div className="col-span-full text-center py-8 text-muted-foreground">
              {t('sales.noProducts', 'لا توجد منتجات')}
            </div>
          ) : (
            filteredProducts.map((product) => (
              <Card 
                key={product.id} 
                className="cursor-pointer hover:shadow-md active:scale-[0.99] transition-all min-h-28 flex flex-col"
                onClick={() => handleAddProduct(product)}
              >
                <CardContent className="p-3 flex-1 flex flex-col">
                  <div className="flex items-start justify-between gap-2">
                    <h3 className="font-medium leading-tight line-clamp-2">
                      <bdi>{product.name}</bdi>
                    </h3>
                    <Badge variant={product.taxRate > 0 ? 'default' : 'outline'} className="shrink-0">
                      {formatTaxRate(product.taxRate)}
                    </Badge>
                  </div>
                  <p className="mt-auto pt-2 text-sm font-semibold">
                    {formatMoney(product.sellingPrice, i18n.language)}
                    <span className="text-muted-foreground font-normal"> / <bdi>{product.unitName}</bdi></span>
                  </p>
                </CardContent>
              </Card>
            ))
          )}
        </div>
      </div>
      
      {/* Right Side - Cart */}
      <div className="w-full md:w-96 flex flex-col border-l">
        <Card className="flex-1 flex flex-col">
          <CardHeader>
            <CardTitle className="flex items-center justify-between">
              <span>{t('sales.cart', 'السلة')}</span>
              {items.length > 0 && (
                <Badge variant="secondary">{items.length}</Badge>
              )}
            </CardTitle>
          </CardHeader>
          <CardContent className="flex-1 overflow-y-auto">
            {items.length === 0 ? (
              <div className="text-center py-8 text-muted-foreground">
                {t('sales.emptyCart', 'سلة فارغة')}
              </div>
            ) : (
              <div className="space-y-3">
                {items.map((item) => (
                  <div key={item.productId} className="border rounded-lg p-3">
                    <div className="flex justify-between items-start">
                      <div className="flex-1 min-w-0">
                        <p className="font-medium truncate">
                          <bdi>{item.name}</bdi>
                        </p>
                        <p className="text-sm text-muted-foreground">
                          {formatQuantity(item.quantity)} <bdi>{item.unitName}</bdi> × {formatMoney(item.unitPrice, i18n.language)}
                        </p>
                        <p className="text-sm font-semibold mt-1">
                          {formatMoney(item.total, i18n.language)}
                        </p>
                      </div>
                      <Button
                        variant="ghost"
                        size="sm"
                        aria-label={t('sales.removeItem', 'حذف')}
                        onClick={(e) => {
                          e.stopPropagation();
                          removeItem(item.productId);
                        }}
                      >
                        ✕
                      </Button>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </CardContent>
          
          {/* Totals */}
          <div className="border-t p-4 space-y-2">
            <div className="flex justify-between">
              <span>{t('sales.subtotal', 'المجموع الفرعي')}</span>
              <span>{formatMoney(getTotal(), i18n.language)}</span>
            </div>
            <div className="flex justify-between">
              <span>{t('sales.tax', 'الضريبة')}</span>
              <span>{formatMoney(getTaxTotal(), i18n.language)}</span>
            </div>
            <div className="flex justify-between font-bold text-lg border-t pt-2">
              <span>{t('sales.total', 'الإجمالي')}</span>
              <span>{formatMoney(getTotalWithTax(), i18n.language)}</span>
            </div>
          </div>
          
          {/* Payment Buttons */}
          <div className="p-4 space-y-2">
            <Button 
              className="w-full" 
              size="lg"
              data-cash-payment
              disabled={items.length === 0}
            >
              {t('sales.payCash', 'دفع نقدي')}
            </Button>
            <Button 
              variant="outline" 
              className="w-full" 
              data-card-payment
              disabled={items.length === 0}
            >
              {t('sales.payCard', 'دفع ببطاقة')}
            </Button>
          </div>
        </Card>
      </div>
    </div>
  );
}