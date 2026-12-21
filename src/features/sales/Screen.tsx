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
  const { t } = useTranslation();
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
    const barcode = prompt(t('scanBarcode', 'مسح الباركود') as string);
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
          <h1 className="text-xl font-bold" dir="rtl">{t('title', 'البيع')}</h1>
          <div className="flex gap-2">
            <Button 
              variant="outline" 
              size="sm"
              onKeyDown={(e: KeyboardEvent<HTMLButtonElement>) => e.key === 'Enter' && handleScanBarcode()}
            >
              {t('scanBarcode', 'مسح الباركود')}
            </Button>
          </div>
        </header>
        
        {/* Search */}
        <div className="p-4 border-b">
          <Input
            type="text"
            placeholder={t('searchProducts', 'ابحث عن منتج...') as string}
            value={searchTerm}
            onKeyDown={(e: KeyboardEvent<HTMLInputElement>) => e.key === 'Escape' && setSearchTerm('')}
            onChange={(e) => setSearchTerm(e.target.value)}
            className="text-end"
          />
        </div>
        
        {/* Products Grid */}
        <div className="flex-1 overflow-y-auto p-4 grid grid-cols-2 md:grid-cols-3 gap-4">
          {filteredProducts.length === 0 ? (
            <div className="col-span-full text-center py-8 text-muted-foreground">
              {t('noProducts', 'لا توجد منتجات')}
            </div>
          ) : (
            filteredProducts.map((product) => (
              <Card 
                key={product.id} 
                className="cursor-pointer hover:shadow-md transition-shadow"
                onClick={() => handleAddProduct(product)}
              >
                <CardContent className="p-4">
                  <div className="flex justify-between items-start">
                    <div>
                      <h3 className="font-medium" dir="rtl">{product.name}</h3>
                      <p className="text-sm text-muted-foreground">
                        {product.unitName}
                      </p>
                      <p className="text-sm text-muted-foreground">
                        {formatMoney(product.sellingPrice)} / {product.unitName}
                      </p>
                    </div>
                    <Badge variant={product.taxRate > 0 ? 'default' : 'outline'}>
                        {formatTaxRate(product.taxRate)}
                      </Badge>
                  </div>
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
            <CardTitle>{t('cart', 'السلة')}</CardTitle>
          </CardHeader>
          <CardContent className="flex-1 overflow-y-auto">
            {items.length === 0 ? (
              <div className="text-center py-8 text-muted-foreground">
                {t('emptyCart', 'سلة فارغة')}
              </div>
            ) : (
              <div className="space-y-3">
                {items.map((item) => (
                  <div key={item.productId} className="border rounded-lg p-3">
                    <div className="flex justify-between items-start">
                      <div className="flex-1 min-w-0">
                        <p className="font-medium" dir="rtl">{item.name}</p>
                        <p className="text-sm text-muted-foreground">
                          {formatQuantity(item.quantity)} {item.unitName} × {formatMoney(item.unitPrice)}
                        </p>
                      </div>
                      <Button
                        variant="ghost"
                        size="sm"
                        onClick={() => removeItem(item.productId)}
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
              <span>{t('subtotal', 'المجمو الفرعي')}</span>
              <span>{formatMoney(getTotal())}</span>
            </div>
            <div className="flex justify-between">
              <span>{t('tax', 'الضريبة')}</span>
              <span>{formatMoney(getTaxTotal())}</span>
            </div>
            <div className="flex justify-between font-bold text-lg border-t pt-2">
              <span>{t('total', 'الإجمالي')}</span>
              <span>{formatMoney(getTotalWithTax())}</span>
            </div>
          </div>
          
          {/* Payment Buttons */}
          <div className="p-4 space-y-2">
            <Button 
              className="w-full" 
              size="lg"
              data-cash-payment
            >
              {t('payCash', 'دفع نقدي')}
            </Button>
            <Button variant="outline" className="w-full" data-card-payment>
              {t('payCard', 'دفع ببطاقة')}
            </Button>
          </div>
        </Card>
      </div>
    </div>
  );
}