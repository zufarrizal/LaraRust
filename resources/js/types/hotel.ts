export type UserRole = 'admin' | 'receptionist' | 'housekeeping' | 'guest';

export interface AuthUser {
    id: number;
    name: string;
    email: string;
    phone?: string | null;
    role: UserRole;
    is_staff: boolean;
    is_admin: boolean;
    can_manage_front_desk: boolean;
}

export interface SharedProps {
    name: string;
    status?: string | null;
    auth?: {
        user: AuthUser | null;
    };
    [key: string]: unknown;
}

export type RoomStatus = 'available' | 'occupied' | 'dirty' | 'cleaning' | 'maintenance';
export type ReservationStatus = 'pending' | 'confirmed' | 'checked_in' | 'checked_out' | 'cancelled' | 'no_show';
export type ReservationSource = 'website' | 'walk_in' | 'phone' | 'corporate';
export type VipTier = 'standard' | 'silver' | 'gold' | 'platinum';
export type IdType = 'ktp' | 'passport' | 'driver_license';
export type PaymentType = 'deposit' | 'settlement' | 'refund';
export type PaymentMethod = 'cash' | 'credit_card' | 'debit_card' | 'bank_transfer' | 'qris';
export type HousekeepingStatus = 'pending' | 'in_progress' | 'inspected' | 'completed';
export type HousekeepingTaskType = 'checkout_clean' | 'stayover_refresh' | 'deep_clean' | 'maintenance_check';
export type TaskPriority = 'low' | 'normal' | 'high' | 'urgent';

export interface RoomType {
    id: number;
    code: string;
    name: string;
    slug: string;
    description: string;
    base_rate: string;
    max_adults: number;
    max_children: number;
    bed_configuration: string;
    area_sqm: number;
    amenities: string[];
    image_url: string | null;
    is_active: boolean;
}

export interface Room {
    id: number;
    room_type_id: number;
    room_number: string;
    floor: number;
    status: RoomStatus;
    housekeeping_notes: string | null;
    is_active: boolean;
}

export interface NightBreakdown {
    date: string;
    rate: string;
    applied_rule: string | null;
}

export interface QuoteBreakdown {
    nights_count: number;
    nights: NightBreakdown[];
    average_nightly_rate: string;
    subtotal: string;
    discount_amount: string;
    promo_applied: string | null;
    rate_plan_id: number | null;
    service_charge_amount: string;
    tax_amount: string;
    total_amount: string;
}

export interface AvailableRoomType {
    room_type: RoomType;
    available_count: number;
    candidate_room_ids: number[];
    quote: QuoteBreakdown;
}

export interface FolioItem {
    id: number;
    reservation_id: number;
    service_item_id: number | null;
    item_type: 'room_charge' | 'extra_service' | 'discount' | 'adjustment';
    description: string;
    quantity: number;
    unit_price: string;
    tax_amount: string;
    total_amount: string;
    posted_date: string;
    is_voided: boolean;
    void_reason: string | null;
    created_at: string;
}

export interface Payment {
    id: number;
    reservation_id: number;
    receipt_number: string;
    payment_type: PaymentType;
    method: PaymentMethod;
    amount: string;
    reference_number: string | null;
    notes: string | null;
    paid_at: string;
}

export interface FolioSummary {
    reservation_id: number;
    items: FolioItem[];
    payments: Payment[];
    room_charges_total: string;
    extras_total: string;
    discounts_total: string;
    gross_total: string;
    payments_total: string;
    refunds_total: string;
    net_paid: string;
    balance_due: string;
}

export interface DashboardMetrics {
    total_rooms: number;
    sellable_rooms: number;
    occupied_rooms: number;
    available_rooms: number;
    dirty_rooms: number;
    maintenance_rooms: number;
    occupancy_rate: string;
    adr: string;
    revpar: string;
    todays_arrivals: number;
    todays_departures: number;
    in_house_count: number;
    pending_housekeeping: number;
    todays_revenue: string;
}

export interface AuditTrendPoint {
    date: string;
    occupancy_rate: number;
    room_revenue: number;
    extra_revenue: number;
    adr: number;
    revpar: number;
}

export interface ServiceItem {
    id: number;
    code: string;
    name: string;
    category: 'fnb' | 'laundry' | 'transport' | 'spa' | 'extra_bed' | 'late_checkout';
    unit_price: string;
    is_taxable: boolean;
    is_active: boolean;
}

export interface RatePlan {
    id: number;
    room_type_id: number | null;
    name: string;
    rule_type: 'weekend' | 'seasonal' | 'promo';
    promo_code: string | null;
    adjustment_type: 'percentage' | 'fixed';
    adjustment_value: string;
    start_date: string | null;
    end_date: string | null;
    is_active: boolean;
}

export interface Guest {
    id: number;
    full_name: string;
    email: string;
    phone: string;
    id_type: IdType;
    id_number: string | null;
    nationality: string;
    vip_tier: VipTier;
    preferences_notes: string | null;
}

export function formatCurrency(value: string | number): string {
    const num = typeof value === 'number' ? value : Number.parseFloat(value || '0');
    return new Intl.NumberFormat('en-US', {
        style: 'currency',
        currency: 'USD',
        minimumFractionDigits: 2,
    }).format(Number.isFinite(num) ? num : 0);
}

export function statusBadgeClass(status: string): string {
    switch (status) {
        case 'available':
        case 'checked_in':
        case 'completed':
        case 'inspected':
            return 'border-emerald-500/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300';
        case 'confirmed':
        case 'in_progress':
        case 'cleaning':
            return 'border-sky-500/30 bg-sky-500/10 text-sky-700 dark:text-sky-300';
        case 'pending':
        case 'dirty':
        case 'high':
            return 'border-amber-500/30 bg-amber-500/10 text-amber-700 dark:text-amber-300';
        case 'occupied':
            return 'border-indigo-500/30 bg-indigo-500/10 text-indigo-700 dark:text-indigo-300';
        case 'cancelled':
        case 'no_show':
        case 'maintenance':
        case 'urgent':
            return 'border-rose-500/30 bg-rose-500/10 text-rose-700 dark:text-rose-300';
        default:
            return 'border-border bg-muted text-muted-foreground';
    }
}

export function humanizeEnum(value: string): string {
    return value
        .split('_')
        .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
        .join(' ');
}
