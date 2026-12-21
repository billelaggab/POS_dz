import { create } from 'zustand';

/**
 * Cart item types
 */
export interface CartItem {
  productId: string;
  name: string;
  quantity: number; // in milliQTY (thousandths)
  unitPrice: number; // in centimes
  taxRate: number; // in basis points (1900 = 19%)
  total: number; // in centimes
  subtotal: number; // in centimes (before tax)
  taxAmount: number; // in centimes
  unitName?: string; // optional unit name
}

export interface CartState {
  items: CartItem[];
  customerId: string | null;
  createdAt: number;
  
  addItem: (item: Omit<CartItem, 'total' | 'subtotal' | 'taxAmount'>) => void;
  removeItem: (productId: string) => void;
  clearItem: (productId: string, quantity: number) => void;
  updateQuantity: (productId: string, quantity: number) => void;
  clear: () => void;
  getTotal: () => number; // in centimes
  getTotalWithTax: () => number; // in centimes
  getTaxTotal: () => number; // in centimes
  getItemCount: () => number;
}

/**
 * Calculate tax from total (TTC inclusive)
 * tax = round_half_away(total * rate / (10000 + rate))
 */
function calculateTax(total: number, taxRate: number): number {
  if (taxRate === 0) return 0;
  const tax = Math.round((total * taxRate) / (10000 + taxRate));
  return tax;
}

/**
 * Round half away from zero
 */
function roundHalfAwayZero(value: number): number {
  return Math.sign(value) * Math.floor(Math.abs(value) + 0.5);
}

export const useCartStore = create<CartState>((set, get) => ({
  items: [],
  customerId: null,
  createdAt: Date.now(),
  
  addItem: (itemData: Omit<CartItem, 'total' | 'subtotal' | 'taxAmount'>): void => {
    const items = get().items;
    const existingItem = items.find(i => i.productId === itemData.productId);
    
    if (existingItem) {
      // Merge with existing item
      const newQty = existingItem.quantity + itemData.quantity;
      const total = newQty * itemData.unitPrice / 1000; // quantity_milli * unitPrice
      const roundSubtotal = roundHalfAwayZero(total);
      const taxAmount = calculateTax(roundSubtotal, itemData.taxRate);
      
      set({
        items: items.map(i => 
          i.productId === itemData.productId ? {
            ...i,
            quantity: newQty,
            total: roundSubtotal + taxAmount,
            subtotal: roundSubtotal,
            taxAmount
          } : i
        )
      });
    } else {
      const total = itemData.quantity * itemData.unitPrice / 1000;
      const roundSubtotal = roundHalfAwayZero(total);
      const taxAmount = calculateTax(roundSubtotal, itemData.taxRate);
      
      set({
        items: [...items, {
          productId: itemData.productId,
          name: itemData.name,
          quantity: itemData.quantity,
          unitPrice: itemData.unitPrice,
          taxRate: itemData.taxRate,
          subtotal: roundSubtotal,
          taxAmount,
          total: roundSubtotal + taxAmount
        }]
      });
    }
  },
  
  removeItem: (productId: string): void => {
    set(state => ({
      items: state.items.filter(i => i.productId !== productId)
    }));
  },
  
  clearItem: (productId: string, quantity: number): void => {
    const items = get().items;
    const item = items.find(i => i.productId === productId);
    
    if (!item) return;
    
    const newQty = item.quantity - quantity;
    
    if (newQty <= 0) {
      set({ items: items.filter(i => i.productId !== productId) });
    } else {
      const total = newQty * item.unitPrice / 1000;
      const roundSubtotal = roundHalfAwayZero(total);
      const taxAmount = calculateTax(roundSubtotal, item.taxRate);
      
      set({
        items: items.map(i =>
          i.productId === productId ? {
            ...i,
            quantity: newQty,
            subtotal: roundSubtotal,
            taxAmount,
            total: roundSubtotal + taxAmount
          } : i
        )
      });
    }
  },
  
  updateQuantity: (productId: string, quantity: number): void => {
    const items = get().items;
    const item = items.find(i => i.productId === productId);
    
    if (!item) return;
    
    if (quantity <= 0) {
      set({ items: items.filter(i => i.productId !== productId) });
      return;
    }
    
    const total = quantity * item.unitPrice / 1000;
    const roundSubtotal = roundHalfAwayZero(total);
    const taxAmount = calculateTax(roundSubtotal, item.taxRate);
    
    set({
      items: items.map(i =>
        i.productId === productId ? {
          ...i,
          quantity,
          subtotal: roundSubtotal,
          taxAmount,
          total: roundSubtotal + taxAmount
        } : i
      )
    });
  },
  
  clear: (): void => set({ items: [], customerId: null, createdAt: Date.now() }),
  
  getTotal: (): number => {
    return get().items.reduce((sum, item) => sum + item.subtotal, 0);
  },
  
  getTotalWithTax: (): number => {
    return get().items.reduce((sum, item) => sum + item.total, 0);
  },
  
  getTaxTotal: (): number => {
    return get().items.reduce((sum, item) => sum + item.taxAmount, 0);
  },
  
  getItemCount: (): number => {
    return get().items.reduce((sum, item) => sum + Math.floor(item.quantity / 1000), 0);
  }
}));