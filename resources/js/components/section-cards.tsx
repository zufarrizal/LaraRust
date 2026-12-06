import { BedDoubleIcon, SparklesIcon, TrendingUpIcon, WalletIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Card, CardAction, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { type DashboardMetrics, formatCurrency } from '@/types/hotel';

export function SectionCards({ metrics }: { metrics: DashboardMetrics }) {
    return (
        <div className="grid grid-cols-1 gap-4 px-4 *:data-[slot=card]:bg-gradient-to-t *:data-[slot=card]:from-primary/5 *:data-[slot=card]:to-card *:data-[slot=card]:shadow-xs lg:px-6 @xl/main:grid-cols-2 @5xl/main:grid-cols-4 dark:*:data-[slot=card]:bg-card">
            <Card className="@container/card">
                <CardHeader>
                    <CardDescription>Occupancy Rate</CardDescription>
                    <CardTitle className="text-2xl font-semibold tabular-nums @[250px]/card:text-3xl">
                        {metrics.occupancy_rate}%
                    </CardTitle>
                    <CardAction>
                        <Badge variant="outline">
                            <BedDoubleIcon />
                            {metrics.occupied_rooms}/{metrics.sellable_rooms}
                        </Badge>
                    </CardAction>
                </CardHeader>
                <CardFooter className="flex-col items-start gap-1.5 text-sm">
                    <div className="line-clamp-1 flex gap-2 font-medium">
                        {metrics.available_rooms} clean rooms ready for sale
                    </div>
                    <div className="text-muted-foreground">
                        {metrics.maintenance_rooms} out of order · {metrics.total_rooms} total keys
                    </div>
                </CardFooter>
            </Card>

            <Card className="@container/card">
                <CardHeader>
                    <CardDescription>Average Daily Rate (ADR)</CardDescription>
                    <CardTitle className="text-2xl font-semibold tabular-nums @[250px]/card:text-3xl">
                        {formatCurrency(metrics.adr)}
                    </CardTitle>
                    <CardAction>
                        <Badge variant="outline">
                            <TrendingUpIcon />
                            In-House
                        </Badge>
                    </CardAction>
                </CardHeader>
                <CardFooter className="flex-col items-start gap-1.5 text-sm">
                    <div className="line-clamp-1 flex gap-2 font-medium">RevPAR: {formatCurrency(metrics.revpar)}</div>
                    <div className="text-muted-foreground">
                        Nightly room run rate: {formatCurrency(metrics.todays_revenue)}
                    </div>
                </CardFooter>
            </Card>

            <Card className="@container/card">
                <CardHeader>
                    <CardDescription>Front Desk Queue</CardDescription>
                    <CardTitle className="text-2xl font-semibold tabular-nums @[250px]/card:text-3xl">
                        {metrics.todays_arrivals} / {metrics.todays_departures}
                    </CardTitle>
                    <CardAction>
                        <Badge variant="outline">
                            <WalletIcon />
                            Arr / Dep
                        </Badge>
                    </CardAction>
                </CardHeader>
                <CardFooter className="flex-col items-start gap-1.5 text-sm">
                    <div className="line-clamp-1 flex gap-2 font-medium">
                        {metrics.in_house_count} active in-house stays
                    </div>
                    <div className="text-muted-foreground">Today&apos;s expected arrivals &amp; departures</div>
                </CardFooter>
            </Card>

            <Card className="@container/card">
                <CardHeader>
                    <CardDescription>Housekeeping Queue</CardDescription>
                    <CardTitle className="text-2xl font-semibold tabular-nums @[250px]/card:text-3xl">
                        {metrics.pending_housekeeping}
                    </CardTitle>
                    <CardAction>
                        <Badge variant="outline">
                            <SparklesIcon />
                            {metrics.dirty_rooms} Dirty
                        </Badge>
                    </CardAction>
                </CardHeader>
                <CardFooter className="flex-col items-start gap-1.5 text-sm">
                    <div className="line-clamp-1 flex gap-2 font-medium">Active room turnover tasks</div>
                    <div className="text-muted-foreground">Auto-dispatched on guest check-out</div>
                </CardFooter>
            </Card>
        </div>
    );
}
