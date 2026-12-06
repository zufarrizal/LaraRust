import { Form, Head, router, usePage } from '@inertiajs/react';
import {
    BedDoubleIcon,
    CalendarIcon,
    CheckCircle2Icon,
    Maximize2Icon,
    SearchIcon,
    SparklesIcon,
    TagIcon,
    UsersIcon,
} from 'lucide-react';
import { useState } from 'react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Separator } from '@/components/ui/separator';
import { Textarea } from '@/components/ui/textarea';
import { PublicLayout } from '@/layouts/PublicLayout';
import { type AvailableRoomType, type SharedProps, formatCurrency } from '@/types/hotel';

interface HomeProps {
    filters: {
        check_in: string;
        check_out: string;
        adults: number;
        children: number;
        promo_code: string;
    };
    availableRoomTypes: AvailableRoomType[];
}

export default function Home({ filters, availableRoomTypes }: HomeProps) {
    const { props } = usePage<SharedProps>();
    const user = props.auth?.user ?? null;

    const [checkIn, setCheckIn] = useState(filters.check_in);
    const [checkOut, setCheckOut] = useState(filters.check_out);
    const [adults, setAdults] = useState(String(filters.adults));
    const [children, setChildren] = useState(String(filters.children));
    const [promoCode, setPromoCode] = useState(filters.promo_code);

    const [selectedOffer, setSelectedOffer] = useState<AvailableRoomType | null>(null);
    const [quoteDetailOffer, setQuoteDetailOffer] = useState<AvailableRoomType | null>(null);

    function handleSearch(e: React.FormEvent) {
        e.preventDefault();
        router.get(
            '/',
            {
                check_in: checkIn,
                check_out: checkOut,
                adults,
                children,
                promo_code: promoCode.trim() || undefined,
            },
            { preserveState: true, preserveScroll: true },
        );
    }

    return (
        <PublicLayout>
            <Head title="The Aurelia Grand Hotel · Luxury Stays & Suites" />

            {/* Hero & Live Availability Search */}
            <section className="border-b bg-gradient-to-b from-muted/50 to-background">
                <div className="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:py-16">
                    <div className="max-w-2xl space-y-3">
                        <Badge variant="outline" className="gap-1.5">
                            <SparklesIcon className="size-3.5" />
                            Real-Time Inventory &amp; Dynamic Rates
                        </Badge>
                        <h1 className="text-3xl font-semibold tracking-tight sm:text-4xl">
                            Refined Urban Sanctuary at The Aurelia Grand Hotel
                        </h1>
                        <p className="text-muted-foreground">
                            Search live room availability, review itemized nightly rates and corporate privileges, and
                            confirm your reservation instantaneously.
                        </p>
                    </div>

                    <Card className="mt-8">
                        <CardContent className="pt-6">
                            <form onSubmit={handleSearch} className="grid grid-cols-1 gap-4 md:grid-cols-6">
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="search-checkin" className="flex items-center gap-1.5 text-xs">
                                        <CalendarIcon className="size-3.5" />
                                        Check-In
                                    </Label>
                                    <Input
                                        id="search-checkin"
                                        type="date"
                                        value={checkIn}
                                        onChange={(e) => setCheckIn(e.target.value)}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="search-checkout" className="flex items-center gap-1.5 text-xs">
                                        <CalendarIcon className="size-3.5" />
                                        Check-Out
                                    </Label>
                                    <Input
                                        id="search-checkout"
                                        type="date"
                                        value={checkOut}
                                        onChange={(e) => setCheckOut(e.target.value)}
                                        required
                                    />
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="search-adults" className="text-xs">
                                        Adults
                                    </Label>
                                    <Select value={adults} onValueChange={setAdults}>
                                        <SelectTrigger id="search-adults">
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {[1, 2, 3, 4].map((n) => (
                                                <SelectItem key={n} value={String(n)}>
                                                    {n} Adult{n > 1 ? 's' : ''}
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="search-children" className="text-xs">
                                        Children
                                    </Label>
                                    <Select value={children} onValueChange={setChildren}>
                                        <SelectTrigger id="search-children">
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {[0, 1, 2].map((n) => (
                                                <SelectItem key={n} value={String(n)}>
                                                    {n} {n === 1 ? 'Child' : 'Children'}
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                </div>
                                <div className="flex flex-col gap-1.5">
                                    <Label htmlFor="search-promo" className="flex items-center gap-1.5 text-xs">
                                        <TagIcon className="size-3.5" />
                                        Promo Code
                                    </Label>
                                    <Input
                                        id="search-promo"
                                        placeholder="e.g. CORP15"
                                        value={promoCode}
                                        onChange={(e) => setPromoCode(e.target.value.toUpperCase())}
                                    />
                                </div>
                                <div className="flex items-end">
                                    <Button type="submit" className="w-full">
                                        <SearchIcon className="mr-2 size-4" />
                                        Check Availability
                                    </Button>
                                </div>
                            </form>
                        </CardContent>
                    </Card>
                </div>
            </section>

            {/* Available Room Suites */}
            <section className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
                <div className="mb-6 flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h2 className="text-xl font-semibold tracking-tight">Rooms &amp; Suites</h2>
                        <p className="text-sm text-muted-foreground">
                            Showing live inventory for {filters.check_in} to {filters.check_out} ({filters.adults}{' '}
                            adults, {filters.children} children)
                        </p>
                    </div>
                    {availableRoomTypes[0]?.quote.promo_applied && (
                        <Badge variant="secondary" className="gap-1.5">
                            <CheckCircle2Icon className="size-3.5 text-emerald-600" />
                            Promo {availableRoomTypes[0].quote.promo_applied} applied
                        </Badge>
                    )}
                </div>

                {availableRoomTypes.length === 0 ? (
                    <Card>
                        <CardContent className="py-12 text-center text-muted-foreground">
                            No room categories accommodate {filters.adults} adults and {filters.children} children in a
                            single suite. Adjust occupancy filters above to view available accommodations.
                        </CardContent>
                    </Card>
                ) : (
                    <div className="grid grid-cols-1 gap-6 md:grid-cols-2">
                        {availableRoomTypes.map((offer) => {
                            const { room_type, available_count, quote } = offer;
                            const isSoldOut = available_count === 0;
                            return (
                                <Card key={room_type.id} className="flex flex-col overflow-hidden">
                                    {room_type.image_url && (
                                        <div className="relative aspect-[16/9] w-full overflow-hidden bg-muted">
                                            <img
                                                src={room_type.image_url}
                                                alt={room_type.name}
                                                className="h-full w-full object-cover transition-transform duration-300 hover:scale-[1.02]"
                                            />
                                            <div className="absolute top-3 right-3">
                                                <Badge variant={isSoldOut ? 'destructive' : 'secondary'}>
                                                    {isSoldOut
                                                        ? 'Sold Out'
                                                        : `${available_count} room${available_count > 1 ? 's' : ''} left`}
                                                </Badge>
                                            </div>
                                        </div>
                                    )}
                                    <CardHeader>
                                        <div className="flex items-start justify-between gap-4">
                                            <div>
                                                <CardTitle>{room_type.name}</CardTitle>
                                                <CardDescription className="mt-1 flex flex-wrap items-center gap-3 text-xs">
                                                    <span className="flex items-center gap-1">
                                                        <BedDoubleIcon className="size-3.5" />
                                                        {room_type.bed_configuration}
                                                    </span>
                                                    <span className="flex items-center gap-1">
                                                        <UsersIcon className="size-3.5" />
                                                        Up to {room_type.max_adults}A / {room_type.max_children}C
                                                    </span>
                                                    <span className="flex items-center gap-1">
                                                        <Maximize2Icon className="size-3.5" />
                                                        {room_type.area_sqm} m²
                                                    </span>
                                                </CardDescription>
                                            </div>
                                            <div className="text-right">
                                                <div className="text-lg font-semibold tabular-nums">
                                                    {formatCurrency(quote.average_nightly_rate)}
                                                </div>
                                                <div className="text-xs text-muted-foreground">avg / night</div>
                                            </div>
                                        </div>
                                    </CardHeader>
                                    <CardContent className="flex flex-1 flex-col gap-4">
                                        <p className="text-sm text-muted-foreground">{room_type.description}</p>
                                        <div className="flex flex-wrap gap-1.5">
                                            {room_type.amenities.map((amenity) => (
                                                <Badge key={amenity} variant="outline" className="text-xs font-normal">
                                                    {amenity}
                                                </Badge>
                                            ))}
                                        </div>
                                        <div className="mt-auto rounded-md border bg-muted/40 p-3 text-sm">
                                            <div className="flex items-center justify-between">
                                                <span className="text-muted-foreground">
                                                    {quote.nights_count} night{quote.nights_count > 1 ? 's' : ''} total
                                                    (incl. tax &amp; service)
                                                </span>
                                                <span className="font-semibold tabular-nums">
                                                    {formatCurrency(quote.total_amount)}
                                                </span>
                                            </div>
                                            {Number.parseFloat(quote.discount_amount) > 0 && (
                                                <div className="mt-1 flex items-center justify-between text-xs text-emerald-600 dark:text-emerald-400">
                                                    <span>Promo savings ({quote.promo_applied})</span>
                                                    <span>-{formatCurrency(quote.discount_amount)}</span>
                                                </div>
                                            )}
                                        </div>
                                    </CardContent>
                                    <CardFooter className="flex items-center justify-between gap-2 border-t pt-4">
                                        <Button
                                            type="button"
                                            variant="outline"
                                            size="sm"
                                            onClick={() => setQuoteDetailOffer(offer)}
                                        >
                                            Rate Breakdown
                                        </Button>
                                        <Button
                                            type="button"
                                            size="sm"
                                            disabled={isSoldOut}
                                            onClick={() => setSelectedOffer(offer)}
                                        >
                                            {isSoldOut ? 'Unavailable' : 'Reserve Suite'}
                                        </Button>
                                    </CardFooter>
                                </Card>
                            );
                        })}
                    </div>
                )}
            </section>

            {/* Night-by-Night Rate Breakdown Modal */}
            <Dialog open={quoteDetailOffer !== null} onOpenChange={(open) => !open && setQuoteDetailOffer(null)}>
                <DialogContent className="max-w-md">
                    {quoteDetailOffer && (
                        <>
                            <DialogHeader>
                                <DialogTitle>{quoteDetailOffer.room_type.name} · Rate Breakdown</DialogTitle>
                                <DialogDescription>
                                    {filters.check_in} to {filters.check_out} ({quoteDetailOffer.quote.nights_count}{' '}
                                    nights)
                                </DialogDescription>
                            </DialogHeader>
                            <div className="space-y-2 text-sm">
                                {quoteDetailOffer.quote.nights.map((n) => (
                                    <div key={n.date} className="flex items-center justify-between py-1">
                                        <div>
                                            <span className="font-medium">{n.date}</span>
                                            {n.applied_rule && (
                                                <span className="ml-2 text-xs text-muted-foreground">
                                                    ({n.applied_rule})
                                                </span>
                                            )}
                                        </div>
                                        <span className="tabular-nums">{formatCurrency(n.rate)}</span>
                                    </div>
                                ))}
                                <Separator />
                                <div className="flex justify-between text-muted-foreground">
                                    <span>Room Subtotal</span>
                                    <span>{formatCurrency(quoteDetailOffer.quote.subtotal)}</span>
                                </div>
                                {Number.parseFloat(quoteDetailOffer.quote.discount_amount) > 0 && (
                                    <div className="flex justify-between text-emerald-600">
                                        <span>Promo Discount ({quoteDetailOffer.quote.promo_applied})</span>
                                        <span>-{formatCurrency(quoteDetailOffer.quote.discount_amount)}</span>
                                    </div>
                                )}
                                <div className="flex justify-between text-muted-foreground">
                                    <span>Service Charge (10%)</span>
                                    <span>{formatCurrency(quoteDetailOffer.quote.service_charge_amount)}</span>
                                </div>
                                <div className="flex justify-between text-muted-foreground">
                                    <span>Government Tax (11%)</span>
                                    <span>{formatCurrency(quoteDetailOffer.quote.tax_amount)}</span>
                                </div>
                                <Separator />
                                <div className="flex justify-between font-semibold">
                                    <span>Total Stay Estimate</span>
                                    <span>{formatCurrency(quoteDetailOffer.quote.total_amount)}</span>
                                </div>
                            </div>
                        </>
                    )}
                </DialogContent>
            </Dialog>

            {/* Booking Checkout Modal */}
            <Dialog open={selectedOffer !== null} onOpenChange={(open) => !open && setSelectedOffer(null)}>
                <DialogContent className="max-w-lg">
                    {selectedOffer && (
                        <>
                            <DialogHeader>
                                <DialogTitle>Complete Reservation · {selectedOffer.room_type.name}</DialogTitle>
                                <DialogDescription>
                                    {filters.check_in} to {filters.check_out} · {selectedOffer.quote.nights_count}{' '}
                                    night(s) · Total {formatCurrency(selectedOffer.quote.total_amount)}
                                </DialogDescription>
                            </DialogHeader>
                            <Form action="/bookings" method="post" onSuccess={() => setSelectedOffer(null)}>
                                {({ errors, processing }) => (
                                    <div className="flex flex-col gap-4">
                                        <input type="hidden" name="room_type_id" value={selectedOffer.room_type.id} />
                                        <input type="hidden" name="check_in_date" value={filters.check_in} />
                                        <input type="hidden" name="check_out_date" value={filters.check_out} />
                                        <input type="hidden" name="adults" value={filters.adults} />
                                        <input type="hidden" name="children" value={filters.children} />
                                        {selectedOffer.quote.promo_applied && (
                                            <input
                                                type="hidden"
                                                name="promo_code"
                                                value={selectedOffer.quote.promo_applied}
                                            />
                                        )}

                                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                            <div className="flex flex-col gap-1.5 sm:col-span-2">
                                                <Label htmlFor="guest-full-name">Full Name</Label>
                                                <Input
                                                    id="guest-full-name"
                                                    name="full_name"
                                                    defaultValue={user?.name ?? ''}
                                                    required
                                                    placeholder="Daniel Hartono"
                                                />
                                                {errors.full_name && (
                                                    <p className="text-xs text-destructive">{errors.full_name}</p>
                                                )}
                                            </div>
                                            <div className="flex flex-col gap-1.5">
                                                <Label htmlFor="guest-email">Email Address</Label>
                                                <Input
                                                    id="guest-email"
                                                    name="email"
                                                    type="email"
                                                    defaultValue={user?.email ?? ''}
                                                    required
                                                    placeholder="guest@company.com"
                                                />
                                                {errors.email && (
                                                    <p className="text-xs text-destructive">{errors.email}</p>
                                                )}
                                            </div>
                                            <div className="flex flex-col gap-1.5">
                                                <Label htmlFor="guest-phone">Phone Number</Label>
                                                <Input
                                                    id="guest-phone"
                                                    name="phone"
                                                    defaultValue={user?.phone ?? ''}
                                                    required
                                                    placeholder="+62 811-8809-3120"
                                                />
                                                {errors.phone && (
                                                    <p className="text-xs text-destructive">{errors.phone}</p>
                                                )}
                                            </div>
                                            <div className="flex flex-col gap-1.5 sm:col-span-2">
                                                <Label htmlFor="guest-nationality">Nationality</Label>
                                                <Input
                                                    id="guest-nationality"
                                                    name="nationality"
                                                    defaultValue="Indonesia"
                                                />
                                            </div>
                                            <div className="flex flex-col gap-1.5 sm:col-span-2">
                                                <Label htmlFor="guest-requests">Special Requests (Optional)</Label>
                                                <Textarea
                                                    id="guest-requests"
                                                    name="special_requests"
                                                    rows={2}
                                                    placeholder="Late arrival ETA, pillow preference, airport transfer..."
                                                />
                                            </div>
                                        </div>

                                        {errors.room_type_id && (
                                            <p className="text-xs text-destructive">{errors.room_type_id}</p>
                                        )}

                                        <DialogFooter>
                                            <Button
                                                type="button"
                                                variant="outline"
                                                onClick={() => setSelectedOffer(null)}
                                            >
                                                Cancel
                                            </Button>
                                            <Button type="submit" disabled={processing}>
                                                {processing ? 'Confirming...' : 'Confirm Reservation'}
                                            </Button>
                                        </DialogFooter>
                                    </div>
                                )}
                            </Form>
                        </>
                    )}
                </DialogContent>
            </Dialog>
        </PublicLayout>
    );
}
