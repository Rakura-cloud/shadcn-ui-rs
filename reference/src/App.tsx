// The real shadcn components (copied verbatim from ref/ui new-york-v4) laid out exactly like
// examples/gallery, so screenshots of the two line up for a side-by-side comparison.
import { useEffect, useRef, useState, type ReactNode } from "react"
import { ArrowUpDown, ChevronDown, MoreHorizontal } from "lucide-react"
import { Bluetooth, ChevronsUpDown, ArrowRight, BadgeCheck, Info as InfoIcon, Bold, Italic, Underline, ChevronRight, Inbox, Info, Plus, ShieldAlert, TriangleAlert } from "lucide-react"

import { AspectRatio } from "./ui/aspect-ratio"
import { Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from "./ui/breadcrumb"
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "./ui/empty"
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from "./ui/item"
import { Kbd, KbdGroup } from "./ui/kbd"
import { Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink, PaginationNext, PaginationPrevious } from "./ui/pagination"
import { Spinner } from "./ui/spinner"
import { Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow } from "./ui/table"
import { ButtonGroup, ButtonGroupSeparator, ButtonGroupText } from "./ui/button-group"
import { Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldSeparator, FieldSet, FieldTitle } from "./ui/field"
import { RadioGroup, RadioGroupItem } from "./ui/radio-group"
import { Textarea } from "./ui/textarea"
import { Toggle } from "./ui/toggle"
import { ToggleGroup, ToggleGroupItem } from "./ui/toggle-group"
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput, InputGroupText, InputGroupTextarea } from "./ui/input-group"
import { InputOTP, InputOTPGroup, InputOTPSeparator, InputOTPSlot } from "./ui/input-otp"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "./ui/tabs"
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "./ui/accordion"
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "./ui/collapsible"
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "./ui/tooltip"
import { Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle, PopoverTrigger } from "./ui/popover"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "./ui/dialog"
import { AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogMedia, AlertDialogTitle, AlertDialogTrigger } from "./ui/alert-dialog"
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle, SheetTrigger } from "./ui/sheet"
import { HoverCard, HoverCardContent, HoverCardTrigger } from "./ui/hover-card"
import { Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandSeparator, CommandShortcut } from "./ui/command"
import { Calendar } from "./ui/calendar"
import { Area, AreaChart, Bar, BarChart, CartesianGrid, Line, LineChart, XAxis } from "recharts"
import { ChartContainer, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent, type ChartConfig } from "./ui/chart"
import { Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupContent, SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem, SidebarProvider, SidebarSeparator, SidebarTrigger, useSidebar } from "./ui/sidebar"
import { Command as CommandIcon, Home, Inbox as InboxIcon, Search as SearchIcon, Settings as SettingsIcon, Calendar as CalendarGlyph, FolderKanban } from "lucide-react"
import { Toaster } from "./ui/sonner"
import { toast } from "sonner"
import { NativeSelect, NativeSelectOptGroup, NativeSelectOption } from "./ui/native-select"
import { ScrollArea, ScrollBar } from "./ui/scroll-area"
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "./ui/resizable"
import { Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious } from "./ui/carousel"
import { Calculator, Calendar as CalendarIcon, Check, CreditCard, Settings, Smile, User } from "lucide-react"
import { CircleAlert, CircleCheck, FileCode, FileText, GitCommitHorizontal, Globe, Heart, X } from "lucide-react"
import { Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription, AttachmentGroup, AttachmentMedia, AttachmentTitle } from "./ui/attachment"
import { Bubble, BubbleContent, BubbleReactions } from "./ui/bubble"
import { CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader, CodeBlockLine, CodeBlockTitle } from "./ui/code-block"
import { Marker, MarkerContent, MarkerIcon } from "./ui/marker"
import { Message, MessageAvatar, MessageContent, MessageFooter, MessageGroup, MessageHeader } from "./ui/message"
import { MessageScroller, MessageScrollerButton, MessageScrollerContent, MessageScrollerItem, MessageScrollerProvider, MessageScrollerViewport } from "./ui/message-scroller"
import { Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDescription, QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput, QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress, QuestionnaireSkip, QuestionnaireSubmit, QuestionnaireTitle } from "./ui/questionnaire"
import { Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger, TraceDescription, TraceIcon, TraceLine, TraceTitle } from "./ui/trace"
import type { DateRange } from "react-day-picker"
import { Drawer, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger } from "./ui/drawer"
import { DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger } from "./ui/dropdown-menu"
import { ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuItem, ContextMenuLabel, ContextMenuRadioGroup, ContextMenuRadioItem, ContextMenuSeparator, ContextMenuShortcut, ContextMenuSub, ContextMenuSubContent, ContextMenuSubTrigger, ContextMenuTrigger } from "./ui/context-menu"
import { Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator, MenubarShortcut, MenubarSub, MenubarSubContent, MenubarSubTrigger, MenubarTrigger } from "./ui/menubar"
import { NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger, navigationMenuTriggerStyle } from "./ui/navigation-menu"
import { Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectSeparator, SelectTrigger, SelectValue } from "./ui/select"
import { Alert, AlertDescription, AlertTitle } from "./ui/alert"
import { Avatar, AvatarFallback } from "./ui/avatar"
import { Badge } from "./ui/badge"
import { Button } from "./ui/button"
import { Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "./ui/card"
import { Checkbox } from "./ui/checkbox"
import { Input } from "./ui/input"
import { Label } from "./ui/label"
import { Progress } from "./ui/progress"
import { Separator } from "./ui/separator"
import { Skeleton } from "./ui/skeleton"
import { Slider } from "./ui/slider"
import { Switch } from "./ui/switch"

const Caption = ({ children, className = "" }: { children: ReactNode; className?: string }) => (
  <div className={"text-[11px] leading-4 font-medium text-muted-foreground " + className}>{children}</div>
)
const SectionTitle = ({ children }: { children: ReactNode }) => (
  <div className="text-xs leading-4 font-semibold text-foreground">{children}</div>
)
const H1 = ({ children }: { children: ReactNode }) => (
  <div className="text-[28px] leading-[34px] font-semibold text-foreground">{children}</div>
)
const Row = ({ children }: { children: ReactNode }) => <div className="flex items-center gap-2">{children}</div>

const variants = ["default", "destructive", "outline", "secondary", "ghost", "link"] as const
const sizes = ["default", "xs", "sm", "lg", "icon", "icon-xs", "icon-sm", "icon-lg"] as const

function Buttons() {
  const [clicks, setClicks] = useState(0)
  const click = () => setClicks((c) => c + 1)
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Button</H1>
      <Caption>Clicks: {clicks}</Caption>
      {variants.map((variant) => (
        <div key={variant} className="flex w-full flex-col gap-2">
          <SectionTitle>{variant}</SectionTitle>
          <div className="flex flex-wrap">
            {sizes.map((size) => (
              <div key={size} className="flex w-[110px] flex-col items-start gap-1.5">
                <Caption>{size}</Caption>
                {size.startsWith("icon") ? (
                  <Button variant={variant} size={size} aria-label="Add" onClick={click}>
                    <Plus />
                  </Button>
                ) : (
                  <Button variant={variant} size={size} onClick={click}>
                    Button
                  </Button>
                )}
              </div>
            ))}
          </div>
        </div>
      ))}
      <div className="flex w-full flex-col gap-2">
        <SectionTitle>states</SectionTitle>
        <div className="flex flex-wrap items-center gap-4">
          <Button onClick={click}>
            <Plus /> New
          </Button>
          <Button onClick={click}>
            <ArrowRight /> Continue
          </Button>
          <Button disabled>Disabled</Button>
          <Button variant="outline" disabled>
            Disabled
          </Button>
          <Button className="w-40 bg-red-500" onClick={click}>
            Save
          </Button>
        </div>
      </div>
    </div>
  )
}

function Forms() {
  const [checkbox, setCheckbox] = useState(false)
  const [switchOn, setSwitchOn] = useState(false)
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Forms</H1>
      <Caption>
        checkbox: {String(checkbox)}&nbsp;&nbsp;switch: {String(switchOn)}
      </Caption>
      <SectionTitle>checkbox</SectionTitle>
      <div className="flex w-full flex-col gap-2.5">
        <Row>
          <Checkbox id="c1" checked={checkbox} onCheckedChange={(v) => setCheckbox(v === true)} />
          <Label htmlFor="c1">Toggle me</Label>
        </Row>
        <Row>
          <Checkbox checked />
          <Label>Checked</Label>
        </Row>
        <Row>
          <Checkbox checked="indeterminate" />
          <Label>Indeterminate</Label>
        </Row>
        <Row>
          <Checkbox disabled />
          <Label>Disabled</Label>
        </Row>
        <Row>
          <Checkbox checked disabled />
          <Label>Disabled checked</Label>
        </Row>
        <Row>
          <Checkbox aria-invalid />
          <Label>Invalid</Label>
        </Row>
      </div>
      <SectionTitle>switch</SectionTitle>
      <div className="flex w-full flex-col gap-2.5">
        <Row>
          <Switch id="s1" checked={switchOn} onCheckedChange={setSwitchOn} />
          <Label htmlFor="s1">Toggle me</Label>
        </Row>
        <Row>
          <Switch checked />
          <Label>On</Label>
        </Row>
        <Row>
          <Switch disabled />
          <Label>Disabled</Label>
        </Row>
        <Row>
          <Switch checked disabled />
          <Label>Disabled on</Label>
        </Row>
      </div>
    </div>
  )
}

function Inputs() {
  const [email, setEmail] = useState("")
  const [text, setText] = useState("Hello, Rune")
  const [v, setV] = useState(50)
  const [zero, setZero] = useState(0)
  const [hundred, setHundred] = useState(100)
  const [step, setStep] = useState(0)
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Inputs</H1>
      <Caption>
        input: {text}&nbsp;&nbsp;slider: {v}
      </Caption>
      <SectionTitle>input</SectionTitle>
      <div className="flex w-full flex-col gap-2.5">
        <Input placeholder="Email" value={email} onChange={(e) => setEmail(e.target.value)} />
        <Input placeholder="Email" value={text} onChange={(e) => setText(e.target.value)} />
        <Input value={text} disabled readOnly />
        <Input value={text} aria-invalid readOnly />
      </div>
      <SectionTitle>slider</SectionTitle>
      <div className="flex w-full flex-col gap-2.5">
        <Slider value={[v]} onValueChange={([x]) => setV(x)} />
        <Caption>default: {v}</Caption>
        <Slider value={[zero]} onValueChange={([x]) => setZero(x)} />
        <Caption>at 0: {zero}</Caption>
        <Slider value={[hundred]} onValueChange={([x]) => setHundred(x)} />
        <Caption>at 100: {hundred}</Caption>
        <Slider defaultValue={[50]} disabled />
        <Caption>disabled</Caption>
        <Slider value={[step]} step={10} min={0} max={100} onValueChange={([x]) => setStep(x)} />
        <Caption>step 10: {step}</Caption>
      </div>
    </div>
  )
}

const Group = ({ title, children }: { title: string; children: ReactNode }) => (
  <div className="flex w-full flex-col gap-2">
    <SectionTitle>{title}</SectionTitle>
    {children}
  </div>
)

function Display() {
  const [progress, setProgress] = useState(30)
  const badgeVariants = ["default", "secondary", "destructive", "outline", "ghost", "link"] as const
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Display</H1>
      <Group title="badges">
        <div className="flex w-full flex-col gap-2">
          {badgeVariants.map((variant) => (
            <div key={variant} className="flex items-center gap-3">
              <Caption className="w-[88px]">{variant}</Caption>
              <Badge variant={variant}>{variant}</Badge>
            </div>
          ))}
        </div>
      </Group>
      <Group title="card">
        <Card>
          <CardHeader>
            <CardTitle>Project settings</CardTitle>
            <CardDescription>Configure how the gallery renders. Changes apply to every scene.</CardDescription>
            <CardAction>
              <Badge variant="secondary">Beta</Badge>
            </CardAction>
          </CardHeader>
          <CardContent>
            <div className="flex w-full flex-col gap-2">
              <Caption>Render progress</Caption>
              <Progress value={60} />
            </div>
          </CardContent>
          <CardFooter className="justify-end gap-2">
            <Button variant="outline">Cancel</Button>
            <Button>Save</Button>
          </CardFooter>
        </Card>
      </Group>
      <Group title="separator">
        <div className="flex w-full flex-col gap-3">
          <div className="flex w-full flex-col gap-2">
            <Caption>horizontal</Caption>
            <Separator />
          </div>
          <div className="flex items-center gap-3">
            <Caption>vertical</Caption>
            <div className="flex h-10 items-center">
              <Separator orientation="vertical" />
            </div>
          </div>
        </div>
      </Group>
      <Group title="progress">
        <div className="flex w-full flex-col gap-2.5">
          {[0, 25, 50, 75, 100].map((value) => (
            <div key={value} className="flex w-full flex-col gap-1">
              <Caption>{value}%</Caption>
              <Progress value={value} />
            </div>
          ))}
          <div className="flex w-full items-center gap-3">
            <div className="grow">
              <Progress value={progress} />
            </div>
            <Button onClick={() => setProgress((p) => (p >= 100 ? 0 : Math.min(p + 20, 100)))}>Advance</Button>
          </div>
        </div>
      </Group>
      <Group title="skeleton">
        <div className="flex w-full flex-col gap-2.5">
          <Skeleton className="h-5 w-full" />
          <Skeleton className="h-5 w-3/4" />
          <Skeleton className="h-5 w-1/2" />
        </div>
      </Group>
      <Group title="alerts">
        <div className="flex w-full flex-col gap-2.5">
          <Alert>
            <Info />
            <AlertTitle>Heads up</AlertTitle>
            <AlertDescription>Your trial ends in three days.</AlertDescription>
          </Alert>
          <Alert variant="destructive">
            <TriangleAlert />
            <AlertTitle>Something failed</AlertTitle>
            <AlertDescription>The snapshot could not be written.</AlertDescription>
          </Alert>
        </div>
      </Group>
      <Group title="avatars">
        <div className="flex items-center gap-3">
          <Avatar>
            <AvatarFallback>JD</AvatarFallback>
          </Avatar>
          <Avatar size="sm">
            <AvatarFallback className="text-xs">AK</AvatarFallback>
          </Avatar>
          <Avatar size="lg">
            <AvatarFallback>MR</AvatarFallback>
          </Avatar>
        </div>
      </Group>
    </div>
  )
}


function Blocks() {
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Blocks</H1>
      <Group title="kbd">
        <div className="flex items-center gap-3">
          <Kbd>⌘</Kbd>
          <KbdGroup>
            <Kbd>⌘</Kbd>
            <Kbd>K</Kbd>
          </KbdGroup>
          <Kbd>Enter</Kbd>
        </div>
      </Group>
      <Group title="spinner">
        <div className="flex items-center gap-4">
          <Spinner />
          <Spinner className="size-6" />
          <Spinner className="size-8 text-muted-foreground" />
        </div>
      </Group>
      <Group title="empty">
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Inbox />
            </EmptyMedia>
            <EmptyTitle>No projects yet</EmptyTitle>
            <EmptyDescription>You haven&apos;t created any projects yet. Get started by creating your first project.</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button>Create project</Button>
          </EmptyContent>
        </Empty>
      </Group>
      <Group title="table">
        <Table>
          <TableCaption>A list of your recent invoices.</TableCaption>
          <TableHeader>
            <TableRow>
              <TableHead className="w-[100px]">Invoice</TableHead>
              <TableHead>Status</TableHead>
              <TableHead>Method</TableHead>
              <TableHead className="text-right">Amount</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {[
              ["INV001", "Paid", "Credit Card", "$250.00"],
              ["INV002", "Pending", "PayPal", "$150.00"],
              ["INV003", "Unpaid", "Bank Transfer", "$350.00"],
            ].map(([a, b, c, d]) => (
              <TableRow key={a}>
                <TableCell className="font-medium">{a}</TableCell>
                <TableCell>{b}</TableCell>
                <TableCell>{c}</TableCell>
                <TableCell className="text-right">{d}</TableCell>
              </TableRow>
            ))}
          </TableBody>
          <TableFooter>
            <TableRow>
              <TableCell colSpan={3}>Total</TableCell>
              <TableCell className="text-right">$750.00</TableCell>
            </TableRow>
          </TableFooter>
        </Table>
      </Group>
      <Group title="breadcrumb">
        <div className="flex flex-col gap-3">
          <Breadcrumb>
            <BreadcrumbList>
              <BreadcrumbItem>
                <BreadcrumbLink href="#">Home</BreadcrumbLink>
              </BreadcrumbItem>
              <BreadcrumbSeparator />
              <BreadcrumbItem>
                <BreadcrumbLink href="#">Components</BreadcrumbLink>
              </BreadcrumbItem>
              <BreadcrumbSeparator />
              <BreadcrumbItem>
                <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
              </BreadcrumbItem>
            </BreadcrumbList>
          </Breadcrumb>
          <Breadcrumb>
            <BreadcrumbList>
              <BreadcrumbItem>
                <BreadcrumbLink href="#">Home</BreadcrumbLink>
              </BreadcrumbItem>
              <BreadcrumbSeparator />
              <BreadcrumbItem>
                <BreadcrumbEllipsis />
              </BreadcrumbItem>
              <BreadcrumbSeparator />
              <BreadcrumbItem>
                <BreadcrumbPage>Page</BreadcrumbPage>
              </BreadcrumbItem>
            </BreadcrumbList>
          </Breadcrumb>
        </div>
      </Group>
      <Group title="pagination">
        <Pagination>
          <PaginationContent>
            <PaginationItem>
              <PaginationPrevious href="#" />
            </PaginationItem>
            <PaginationItem>
              <PaginationLink href="#">1</PaginationLink>
            </PaginationItem>
            <PaginationItem>
              <PaginationLink href="#" isActive>
                2
              </PaginationLink>
            </PaginationItem>
            <PaginationItem>
              <PaginationEllipsis />
            </PaginationItem>
            <PaginationItem>
              <PaginationNext href="#" />
            </PaginationItem>
          </PaginationContent>
        </Pagination>
      </Group>
      <Group title="aspect ratio">
        <AspectRatio ratio={16 / 9} className="rounded-lg bg-muted">
          <div className="flex h-full w-full items-center justify-center text-sm text-muted-foreground">16 / 9</div>
        </AspectRatio>
      </Group>
      <Group title="item">
        <div className="flex w-full flex-col gap-4">
          <Item variant="outline">
            <ItemMedia variant="icon">
              <ShieldAlert />
            </ItemMedia>
            <ItemContent>
              <ItemTitle>Security Alert</ItemTitle>
              <ItemDescription>New login detected from unknown device.</ItemDescription>
            </ItemContent>
            <ItemActions>
              <Button size="sm" variant="outline">
                Review
              </Button>
            </ItemActions>
          </Item>
          <Item variant="muted" size="sm">
            <ItemMedia>
              <BadgeCheck className="size-5" />
            </ItemMedia>
            <ItemContent>
              <ItemTitle>Your profile has been verified.</ItemTitle>
            </ItemContent>
            <ItemActions>
              <ChevronRight className="size-4" />
            </ItemActions>
          </Item>
          <Item>
            <ItemContent>
              <ItemTitle>Default item</ItemTitle>
              <ItemDescription>No border, transparent background.</ItemDescription>
            </ItemContent>
          </Item>
        </div>
      </Group>
    </div>
  )
}

function Controls() {
  const [radio, setRadio] = useState("comfortable")
  const [pressed, setPressed] = useState(false)
  const [formats, setFormats] = useState<string[]>(["bold"])
  const [align, setAlign] = useState("left")
  const [message, setMessage] = useState("")
  const [otp, setOtp] = useState("123")
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Controls</H1>
      <Caption>
        radio: {radio}&nbsp;&nbsp;formats: {formats.join(",") || "-"}&nbsp;&nbsp;align: {align}
      </Caption>
      <Group title="textarea">
        <div className="flex w-full flex-col gap-2.5">
          <Textarea placeholder="Type your message here." value={message} onChange={(e) => setMessage(e.target.value)} />
          <Textarea value="Disabled" disabled readOnly />
          <Textarea value="Invalid" aria-invalid readOnly />
        </div>
      </Group>
      <Group title="radio group">
        <RadioGroup value={radio} onValueChange={setRadio}>
          {["default", "comfortable", "compact"].map((v) => (
            <div key={v} className="flex items-center gap-3">
              <RadioGroupItem value={v} id={"r-" + v} />
              <Label htmlFor={"r-" + v}>{v[0].toUpperCase() + v.slice(1)}</Label>
            </div>
          ))}
          <div className="flex items-center gap-3">
            <RadioGroupItem value="off" id="r-off" disabled />
            <Label htmlFor="r-off">Disabled</Label>
          </div>
        </RadioGroup>
      </Group>
      <Group title="toggle">
        <div className="flex flex-wrap items-center gap-2">
          <Toggle aria-label="Toggle bold" pressed={pressed} onPressedChange={setPressed}>
            <Bold />
          </Toggle>
          <Toggle variant="outline" aria-label="Toggle italic">
            <Italic />
          </Toggle>
          <Toggle variant="outline">
            <Italic /> Italic
          </Toggle>
          <Toggle size="sm">Small</Toggle>
          <Toggle size="lg" variant="outline">
            Large
          </Toggle>
          <Toggle disabled>Disabled</Toggle>
        </div>
      </Group>
      <Group title="toggle group">
        <div className="flex flex-col items-start gap-3">
          <ToggleGroup type="multiple" variant="outline" value={formats} onValueChange={setFormats}>
            <ToggleGroupItem value="bold" aria-label="Toggle bold">
              <Bold className="h-4 w-4" />
            </ToggleGroupItem>
            <ToggleGroupItem value="italic" aria-label="Toggle italic">
              <Italic className="h-4 w-4" />
            </ToggleGroupItem>
            <ToggleGroupItem value="underline" aria-label="Toggle underline">
              <Underline className="h-4 w-4" />
            </ToggleGroupItem>
          </ToggleGroup>
          <ToggleGroup type="single" value={align} onValueChange={(v) => v && setAlign(v)}>
            <ToggleGroupItem value="left">Left</ToggleGroupItem>
            <ToggleGroupItem value="center">Center</ToggleGroupItem>
            <ToggleGroupItem value="right">Right</ToggleGroupItem>
          </ToggleGroup>
          <ToggleGroup type="single" variant="outline" spacing={2} size="sm" defaultValue="a">
            <ToggleGroupItem value="a">One</ToggleGroupItem>
            <ToggleGroupItem value="b">Two</ToggleGroupItem>
          </ToggleGroup>
        </div>
      </Group>
      <Group title="button group">
        <div className="flex flex-col items-start gap-3">
          <ButtonGroup>
            <Button variant="outline">Archive</Button>
            <Button variant="outline">Report</Button>
            <Button variant="outline">Snooze</Button>
          </ButtonGroup>
          <ButtonGroup>
            <ButtonGroupText>https://</ButtonGroupText>
            <Button variant="outline">Copy</Button>
          </ButtonGroup>
          <ButtonGroup>
            <Button variant="secondary">Save</Button>
            <ButtonGroupSeparator />
            <Button variant="secondary">Cancel</Button>
          </ButtonGroup>
          <ButtonGroup orientation="vertical">
            <Button variant="outline">Top</Button>
            <Button variant="outline">Bottom</Button>
          </ButtonGroup>
        </div>
      </Group>
      <Group title="input group">
        <div className="flex w-full flex-col gap-2.5">
          <InputGroup>
            <InputGroupInput placeholder="Search..." />
            <InputGroupAddon>
              <InfoIcon />
            </InputGroupAddon>
          </InputGroup>
          <InputGroup>
            <InputGroupAddon>
              <InputGroupText>https://</InputGroupText>
            </InputGroupAddon>
            <InputGroupInput placeholder="example.com" />
            <InputGroupAddon align="inline-end">
              <InputGroupButton>Copy</InputGroupButton>
            </InputGroupAddon>
          </InputGroup>
          <InputGroup>
            <InputGroupTextarea placeholder="Ask, search or chat..." />
            <InputGroupAddon align="block-end" className="justify-between">
              <InputGroupText>0 / 280</InputGroupText>
              <InputGroupButton size="sm" variant="default">
                Send
              </InputGroupButton>
            </InputGroupAddon>
          </InputGroup>
        </div>
      </Group>
      <Group title="input otp">
        <InputOTP maxLength={6} value={otp} onChange={setOtp}>
          <InputOTPGroup>
            <InputOTPSlot index={0} />
            <InputOTPSlot index={1} />
            <InputOTPSlot index={2} />
          </InputOTPGroup>
          <InputOTPSeparator />
          <InputOTPGroup>
            <InputOTPSlot index={3} />
            <InputOTPSlot index={4} />
            <InputOTPSlot index={5} />
          </InputOTPGroup>
        </InputOTP>
      </Group>
      <Group title="field">
        <FieldSet>
          <FieldLegend>Profile</FieldLegend>
          <FieldDescription>This appears on invoices and emails.</FieldDescription>
          <FieldGroup>
            <Field>
              <FieldLabel htmlFor="f-name">Full name</FieldLabel>
              <Input id="f-name" placeholder="Evil Rabbit" />
              <FieldDescription>Use your legal name.</FieldDescription>
            </Field>
            <Field orientation="horizontal">
              <Switch id="f-news" />
              <FieldLabel htmlFor="f-news">Subscribe to the newsletter</FieldLabel>
            </Field>
            <FieldSeparator>Or</FieldSeparator>
            <Field data-invalid="true">
              <FieldLabel htmlFor="f-mail" className="text-destructive">Email</FieldLabel>
              <Input id="f-mail" aria-invalid defaultValue="not-an-email" />
              <FieldError>Enter a valid email address.</FieldError>
            </Field>
          </FieldGroup>
        </FieldSet>
      </Group>
    </div>
  )
}


function Layout() {
  const [tab, setTab] = useState("account")
  const [line, setLine] = useState("overview")
  const [side, setSide] = useState("general")
  const [open, setOpen] = useState<string[]>(["item-1"])
  const [repos, setRepos] = useState(true)
  const note = (t: string) => <div className="text-sm text-muted-foreground">{t}</div>
  const repo = (t: string) => <div className="rounded-md border px-4 py-2 font-mono text-sm">{t}</div>
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Layout</H1>
      <Caption>
        tab: {tab}&nbsp;&nbsp;line: {line}&nbsp;&nbsp;vertical: {side}&nbsp;&nbsp;accordion: {open.join(",") || "-"}
      </Caption>
      <Group title="tabs">
        <Tabs value={tab} onValueChange={setTab} className="w-full">
          <TabsList>
            <TabsTrigger value="account">Account</TabsTrigger>
            <TabsTrigger value="password">Password</TabsTrigger>
            <TabsTrigger value="billing" disabled>Billing</TabsTrigger>
          </TabsList>
          <TabsContent value="account">{note("Make changes to your account here.")}</TabsContent>
          <TabsContent value="password">{note("Change your password here.")}</TabsContent>
        </Tabs>
      </Group>
      <Group title="tabs · line">
        <Tabs value={line} onValueChange={setLine} className="w-full">
          <TabsList variant="line">
            <TabsTrigger value="overview">Overview</TabsTrigger>
            <TabsTrigger value="analytics">Analytics</TabsTrigger>
            <TabsTrigger value="reports">Reports</TabsTrigger>
          </TabsList>
          <TabsContent value="overview">{note("Overview of your project.")}</TabsContent>
          <TabsContent value="analytics">{note("Traffic and engagement.")}</TabsContent>
          <TabsContent value="reports">{note("Monthly reports.")}</TabsContent>
        </Tabs>
      </Group>
      <Group title="tabs · vertical">
        <Tabs value={side} onValueChange={setSide} orientation="vertical" className="w-full">
          <TabsList>
            <TabsTrigger value="general">General</TabsTrigger>
            <TabsTrigger value="security">Security</TabsTrigger>
          </TabsList>
          <TabsContent value="general">{note("General settings.")}</TabsContent>
          <TabsContent value="security">{note("Security settings.")}</TabsContent>
        </Tabs>
      </Group>
      <Group title="accordion">
        <Accordion type="multiple" value={open} onValueChange={setOpen} className="w-full">
          <AccordionItem value="item-1">
            <AccordionTrigger>Is it accessible?</AccordionTrigger>
            <AccordionContent>Yes. It adheres to the WAI-ARIA design pattern.</AccordionContent>
          </AccordionItem>
          <AccordionItem value="item-2">
            <AccordionTrigger>Is it styled?</AccordionTrigger>
            <AccordionContent>Yes. It comes with default styles that match the other components.</AccordionContent>
          </AccordionItem>
          <AccordionItem value="item-3">
            <AccordionTrigger>Is it animated?</AccordionTrigger>
            <AccordionContent>Yes. It is animated by default.</AccordionContent>
          </AccordionItem>
        </Accordion>
      </Group>
      <Group title="collapsible">
        <Collapsible open={repos} onOpenChange={setRepos} className="flex w-[350px] flex-col gap-2">
          <div className="flex items-center justify-between gap-4 px-4">
            <h4 className="text-sm font-semibold">@peduarte starred 3 repositories</h4>
            <CollapsibleTrigger asChild>
              <Button variant="ghost" size="icon" className="size-8">
                <ChevronsUpDown />
                <span className="sr-only">Toggle</span>
              </Button>
            </CollapsibleTrigger>
          </div>
          {repo("@radix-ui/primitives")}
          <CollapsibleContent className="flex flex-col gap-2">
            {repo("@radix-ui/colors")}
            {repo("@stitches/react")}
          </CollapsibleContent>
        </Collapsible>
      </Group>
    </div>
  )
}

const fruits = (
  <>
    <SelectGroup>
      <SelectLabel>Fruits</SelectLabel>
      <SelectItem value="apple">Apple</SelectItem>
      <SelectItem value="banana">Banana</SelectItem>
      <SelectItem value="blueberry">Blueberry</SelectItem>
      <SelectItem value="grapes" disabled>Grapes</SelectItem>
    </SelectGroup>
    <SelectSeparator />
    <SelectGroup>
      <SelectLabel>Vegetables</SelectLabel>
      <SelectItem value="carrot">Carrot</SelectItem>
      <SelectItem value="potato">Potato</SelectItem>
    </SelectGroup>
  </>
)

function Popups() {
  return (
    <TooltipProvider>
      <div className="flex w-full flex-col gap-[18px]">
        <H1>Popups</H1>
        <Group title="tooltip">
          <div className="flex h-24 items-end">
            <Tooltip open>
              <TooltipTrigger asChild>
                <Button variant="outline">Hover</Button>
              </TooltipTrigger>
              <TooltipContent>Add to library</TooltipContent>
            </Tooltip>
          </div>
        </Group>
        <Group title="popover">
          <div className="flex h-56 items-start">
            <Popover open>
              <PopoverTrigger asChild>
                <Button variant="outline">Open popover</Button>
              </PopoverTrigger>
              <PopoverContent>
                <PopoverHeader>
                  <PopoverTitle>Dimensions</PopoverTitle>
                  <PopoverDescription>Set the dimensions for the layer.</PopoverDescription>
                </PopoverHeader>
                <div className="mt-3 flex items-center gap-4">
                  <Label htmlFor="pw">Width</Label>
                  <Input id="pw" defaultValue="100%" className="h-8" />
                </div>
              </PopoverContent>
            </Popover>
          </div>
        </Group>
        <Group title="select">
          <div className="flex items-center gap-2">
            <Select>
              <SelectTrigger className="w-[180px]"><SelectValue placeholder="Select a fruit" /></SelectTrigger>
              <SelectContent>{fruits}</SelectContent>
            </Select>
            <Select defaultValue="banana">
              <SelectTrigger size="sm" className="w-[140px]"><SelectValue /></SelectTrigger>
              <SelectContent>{fruits}</SelectContent>
            </Select>
            <Select disabled>
              <SelectTrigger className="w-[120px]"><SelectValue placeholder="Disabled" /></SelectTrigger>
              <SelectContent>{fruits}</SelectContent>
            </Select>
          </div>
        </Group>
        <Group title="select · open">
          <div className="h-72 pt-24">
            <Select open defaultValue="banana">
              <SelectTrigger className="w-[180px]"><SelectValue placeholder="Select a fruit" /></SelectTrigger>
              <SelectContent>{fruits}</SelectContent>
            </Select>
          </div>
        </Group>
      </div>
    </TooltipProvider>
  )
}

function Dialogs() {
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Dialog</H1>
      <Caption>The dialog is open over the page.</Caption>
      <Dialog open>
        <DialogTrigger asChild>
          <Button variant="outline">Open dialog</Button>
        </DialogTrigger>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Edit profile</DialogTitle>
            <DialogDescription>Make changes to your profile here. Click save when you're done.</DialogDescription>
          </DialogHeader>
          <div className="grid gap-4">
            <div className="grid gap-3">
              <Label htmlFor="name">Name</Label>
              <Input id="name" defaultValue="Pedro Duarte" />
            </div>
            <div className="grid gap-3">
              <Label htmlFor="username">Username</Label>
              <Input id="username" defaultValue="@peduarte" />
            </div>
          </div>
          <DialogFooter>
            <Button variant="outline">Cancel</Button>
            <Button type="submit">Save changes</Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  )
}

function AlertDialogs({ small }: { small: boolean }) {
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Alert dialog</H1>
      <Caption>The alert dialog is open over the page.</Caption>
      <AlertDialog open>
        <AlertDialogTrigger asChild>
          <Button variant="outline">Show dialog</Button>
        </AlertDialogTrigger>
        {small ? (
          <AlertDialogContent size="sm">
            <AlertDialogHeader>
              <AlertDialogMedia>
                <Bluetooth />
              </AlertDialogMedia>
              <AlertDialogTitle>Allow accessory to connect?</AlertDialogTitle>
              <AlertDialogDescription>Do you want to allow the USB accessory to connect to this device?</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Don&apos;t allow</AlertDialogCancel>
              <AlertDialogAction>Allow</AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        ) : (
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Are you absolutely sure?</AlertDialogTitle>
              <AlertDialogDescription>
                This action cannot be undone. This will permanently delete your account and remove your data from our servers.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Cancel</AlertDialogCancel>
              <AlertDialogAction>Continue</AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        )}
      </AlertDialog>
    </div>
  )
}

function Sheets({ side }: { side: "top" | "right" | "bottom" | "left" }) {
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Sheet</H1>
      <Caption>The sheet is open over the page.</Caption>
      <Sheet open>
        <SheetTrigger asChild>
          <Button variant="outline">Open</Button>
        </SheetTrigger>
        <SheetContent side={side}>
          <SheetHeader>
            <SheetTitle>Edit profile</SheetTitle>
            <SheetDescription>Make changes to your profile here. Click save when you&apos;re done.</SheetDescription>
          </SheetHeader>
          <div className="grid flex-1 auto-rows-min gap-6 px-4">
            <div className="grid gap-3">
              <Label htmlFor="sheet-name">Name</Label>
              <Input id="sheet-name" defaultValue="Pedro Duarte" />
            </div>
            <div className="grid gap-3">
              <Label htmlFor="sheet-username">Username</Label>
              <Input id="sheet-username" defaultValue="@peduarte" />
            </div>
          </div>
          <SheetFooter>
            <Button type="submit">Save changes</Button>
            <Button variant="outline">Close</Button>
          </SheetFooter>
        </SheetContent>
      </Sheet>
    </div>
  )
}

function Page({ title, note, children }: { title: string; note: string; children: ReactNode }) {
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>{title}</H1>
      <Caption>{note}</Caption>
      {children}
    </div>
  )
}

function HoverCards() {
  return (
    <Page title="Hover card" note="The card is open under its trigger.">
      <div className="h-[240px]">
        <HoverCard open>
          <HoverCardTrigger asChild>
            <Button variant="link">@nextjs</Button>
          </HoverCardTrigger>
          <HoverCardContent>
            <div className="flex justify-between gap-4">
              <Avatar><AvatarFallback>VC</AvatarFallback></Avatar>
              <div className="space-y-1">
                <h4 className="text-sm font-semibold">@nextjs</h4>
                <p className="text-sm">The React Framework – created and maintained by @vercel.</p>
                <div className="text-xs text-muted-foreground">Joined December 2021</div>
              </div>
            </div>
          </HoverCardContent>
        </HoverCard>
      </div>
    </Page>
  )
}

function Drawers({ side }: { side: "top" | "right" | "bottom" | "left" }) {
  return (
    <Page title="Drawer" note="The drawer is open over the page.">
      <Drawer open direction={side}>
        <DrawerTrigger asChild>
          <Button variant="outline">Open Drawer</Button>
        </DrawerTrigger>
        <DrawerContent>
          <DrawerHeader>
            <DrawerTitle>Move Goal</DrawerTitle>
            <DrawerDescription>Set your daily activity goal.</DrawerDescription>
          </DrawerHeader>
          <div className="p-4 pb-0">
            <div className="flex items-center justify-center space-x-2">
              <Button variant="outline" size="icon" className="size-8 shrink-0 rounded-full"><Plus /></Button>
              <div className="flex-1 text-center">
                <div className="text-7xl font-bold tracking-tighter">350</div>
                <div className="text-[0.70rem] text-muted-foreground uppercase">Calories/day</div>
              </div>
              <Button variant="outline" size="icon" className="size-8 shrink-0 rounded-full"><Plus /></Button>
            </div>
          </div>
          <DrawerFooter>
            <Button>Submit</Button>
            <Button variant="outline">Cancel</Button>
          </DrawerFooter>
        </DrawerContent>
      </Drawer>
    </Page>
  )
}

function Dropdowns({ checks }: { checks: boolean }) {
  return (
    <Page title="Dropdown menu" note="The menu is open under its trigger.">
      <div className="h-[420px]">
        <DropdownMenu open modal={false}>
          <DropdownMenuTrigger asChild>
            <Button variant="outline">Open</Button>
          </DropdownMenuTrigger>
          {checks ? (
            <DropdownMenuContent className="w-56" align="start">
              <DropdownMenuLabel>Appearance</DropdownMenuLabel>
              <DropdownMenuSeparator />
              <DropdownMenuCheckboxItem checked>Status Bar</DropdownMenuCheckboxItem>
              <DropdownMenuCheckboxItem disabled>Activity Bar</DropdownMenuCheckboxItem>
              <DropdownMenuCheckboxItem checked>Panel</DropdownMenuCheckboxItem>
              <DropdownMenuSeparator />
              <DropdownMenuLabel>Panel position</DropdownMenuLabel>
              <DropdownMenuRadioGroup value="bottom">
                <DropdownMenuRadioItem value="top">Top</DropdownMenuRadioItem>
                <DropdownMenuRadioItem value="bottom">Bottom</DropdownMenuRadioItem>
                <DropdownMenuRadioItem value="right">Right</DropdownMenuRadioItem>
              </DropdownMenuRadioGroup>
            </DropdownMenuContent>
          ) : (
            <DropdownMenuContent className="w-56" align="start">
              <DropdownMenuLabel>My Account</DropdownMenuLabel>
              <DropdownMenuItem>Profile<DropdownMenuShortcut>⇧⌘P</DropdownMenuShortcut></DropdownMenuItem>
              <DropdownMenuItem>Billing<DropdownMenuShortcut>⌘B</DropdownMenuShortcut></DropdownMenuItem>
              <DropdownMenuItem>Settings<DropdownMenuShortcut>⌘S</DropdownMenuShortcut></DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem>Team</DropdownMenuItem>
              <DropdownMenuSub open>
                <DropdownMenuSubTrigger>Invite users</DropdownMenuSubTrigger>
                <DropdownMenuSubContent>
                  <DropdownMenuItem>Email</DropdownMenuItem>
                  <DropdownMenuItem>Message</DropdownMenuItem>
                  <DropdownMenuSeparator />
                  <DropdownMenuItem>More...</DropdownMenuItem>
                </DropdownMenuSubContent>
              </DropdownMenuSub>
              <DropdownMenuItem>New Team<DropdownMenuShortcut>⌘+T</DropdownMenuShortcut></DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem>GitHub</DropdownMenuItem>
              <DropdownMenuItem disabled>API</DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem variant="destructive">Log out<DropdownMenuShortcut>⇧⌘Q</DropdownMenuShortcut></DropdownMenuItem>
            </DropdownMenuContent>
          )}
        </DropdownMenu>
      </div>
    </Page>
  )
}

function ContextMenus() {
  const ref = useRef<HTMLDivElement>(null)
  useEffect(() => {
    // The menu has no `open` prop: right-click its area at a fixed point.
    ref.current?.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: 120, clientY: 160, button: 2 }))
  }, [])
  return (
    <Page title="Context menu" note="The menu is open where the area was right-clicked.">
      <ContextMenu modal={false}>
        <ContextMenuTrigger asChild>
          <div ref={ref} className="flex h-[150px] w-[300px] items-center justify-center rounded-md border border-dashed text-sm">Right click here</div>
        </ContextMenuTrigger>
        <ContextMenuContent className="w-52">
          <ContextMenuItem inset>Back<ContextMenuShortcut>⌘[</ContextMenuShortcut></ContextMenuItem>
          <ContextMenuItem inset disabled>Forward<ContextMenuShortcut>⌘]</ContextMenuShortcut></ContextMenuItem>
          <ContextMenuItem inset>Reload<ContextMenuShortcut>⌘R</ContextMenuShortcut></ContextMenuItem>
          <ContextMenuSub open>
            <ContextMenuSubTrigger inset>More Tools</ContextMenuSubTrigger>
            <ContextMenuSubContent className="w-44">
              <ContextMenuItem>Save Page...</ContextMenuItem>
              <ContextMenuItem>Create Shortcut...</ContextMenuItem>
              <ContextMenuSeparator />
              <ContextMenuItem>Developer Tools</ContextMenuItem>
              <ContextMenuSeparator />
              <ContextMenuItem variant="destructive">Delete</ContextMenuItem>
            </ContextMenuSubContent>
          </ContextMenuSub>
          <ContextMenuSeparator />
          <ContextMenuCheckboxItem checked>Show Bookmarks</ContextMenuCheckboxItem>
          <ContextMenuCheckboxItem>Show Full URLs</ContextMenuCheckboxItem>
          <ContextMenuSeparator />
          <ContextMenuRadioGroup value="pedro">
            <ContextMenuLabel inset>People</ContextMenuLabel>
            <ContextMenuRadioItem value="pedro">Pedro Duarte</ContextMenuRadioItem>
            <ContextMenuRadioItem value="colm">Colm Tuite</ContextMenuRadioItem>
          </ContextMenuRadioGroup>
        </ContextMenuContent>
      </ContextMenu>
    </Page>
  )
}

function Menubars() {
  return (
    <Page title="Menubar" note="The File menu is open.">
      <div className="h-[300px]">
        <Menubar value="file">
          <MenubarMenu value="file">
            <MenubarTrigger>File</MenubarTrigger>
            <MenubarContent>
              <MenubarItem>New Tab <MenubarShortcut>⌘T</MenubarShortcut></MenubarItem>
              <MenubarItem>New Window <MenubarShortcut>⌘N</MenubarShortcut></MenubarItem>
              <MenubarItem disabled>New Incognito Window</MenubarItem>
              <MenubarSeparator />
              <MenubarSub open>
                <MenubarSubTrigger>Share</MenubarSubTrigger>
                <MenubarSubContent>
                  <MenubarItem>Email link</MenubarItem>
                  <MenubarItem>Messages</MenubarItem>
                  <MenubarItem>Notes</MenubarItem>
                </MenubarSubContent>
              </MenubarSub>
              <MenubarSeparator />
              <MenubarItem>Print... <MenubarShortcut>⌘P</MenubarShortcut></MenubarItem>
            </MenubarContent>
          </MenubarMenu>
          <MenubarMenu value="edit"><MenubarTrigger>Edit</MenubarTrigger></MenubarMenu>
          <MenubarMenu value="view"><MenubarTrigger>View</MenubarTrigger></MenubarMenu>
          <MenubarMenu value="profiles"><MenubarTrigger>Profiles</MenubarTrigger></MenubarMenu>
        </Menubar>
      </div>
    </Page>
  )
}

const components: { title: string; description: string }[] = [
  { title: "Alert Dialog", description: "A modal dialog that interrupts the user with important content." },
  { title: "Hover Card", description: "For sighted users to preview content available behind a link." },
  { title: "Progress", description: "Displays an indicator showing the completion progress of a task." },
  { title: "Scroll-area", description: "Visually or semantically separates content." },
]

function NavMenus({ viewport }: { viewport: boolean }) {
  return (
    <Page title="Navigation menu" note="The Components item is open.">
      <div className="h-[330px]">
        <NavigationMenu defaultValue="components" viewport={viewport}>
          <NavigationMenuList>
            <NavigationMenuItem value="home">
              <NavigationMenuTrigger>Home</NavigationMenuTrigger>
              <NavigationMenuContent><div className="w-[200px] p-2 text-sm">Welcome</div></NavigationMenuContent>
            </NavigationMenuItem>
            <NavigationMenuItem value="components">
              <NavigationMenuTrigger>Components</NavigationMenuTrigger>
              <NavigationMenuContent>
                <ul className="grid w-[400px] gap-2 md:w-[500px] md:grid-cols-2">
                  {components.map((c) => (
                    <li key={c.title}>
                      <NavigationMenuLink asChild>
                        <a href="#">
                          <div className="text-sm leading-none font-medium">{c.title}</div>
                          <p className="line-clamp-2 text-sm leading-snug text-muted-foreground">{c.description}</p>
                        </a>
                      </NavigationMenuLink>
                    </li>
                  ))}
                </ul>
              </NavigationMenuContent>
            </NavigationMenuItem>
            <NavigationMenuItem>
              <NavigationMenuLink asChild className={navigationMenuTriggerStyle()}>
                <a href="#">Docs</a>
              </NavigationMenuLink>
            </NavigationMenuItem>
          </NavigationMenuList>
        </NavigationMenu>
      </div>
    </Page>
  )
}


function Commands() {
  return (
    <Page title="Command" note="The palette lists every command; the first is active.">
      <Command className="rounded-lg border shadow-md md:min-w-[450px]">
        <CommandInput placeholder="Type a command or search..." />
        <CommandList>
          <CommandEmpty>No results found.</CommandEmpty>
          <CommandGroup heading="Suggestions">
            <CommandItem><CalendarIcon /><span>Calendar</span></CommandItem>
            <CommandItem><Smile /><span>Search Emoji</span></CommandItem>
            <CommandItem disabled><Calculator /><span>Calculator</span></CommandItem>
          </CommandGroup>
          <CommandSeparator />
          <CommandGroup heading="Settings">
            <CommandItem><User /><span>Profile</span><CommandShortcut>⌘P</CommandShortcut></CommandItem>
            <CommandItem><CreditCard /><span>Billing</span><CommandShortcut>⌘B</CommandShortcut></CommandItem>
            <CommandItem><Settings /><span>Settings</span><CommandShortcut>⌘S</CommandShortcut></CommandItem>
          </CommandGroup>
        </CommandList>
      </Command>
    </Page>
  )
}

const frameworks = [
  { value: "next.js", label: "Next.js" },
  { value: "sveltekit", label: "SvelteKit" },
  { value: "nuxt.js", label: "Nuxt.js" },
  { value: "remix", label: "Remix" },
  { value: "astro", label: "Astro" },
]

function Comboboxes({ query }: { query: string }) {
  const value = "next.js"
  return (
    <Page title="Combobox" note="A popover with a searchable list.">
      <div className="h-[320px]">
        <Popover open>
          <PopoverTrigger asChild>
            <Button variant="outline" role="combobox" aria-expanded className="w-[200px] justify-between">
              {frameworks.find((f) => f.value === value)?.label}
              <ChevronsUpDown className="opacity-50" />
            </Button>
          </PopoverTrigger>
          <PopoverContent className="w-[200px] p-0">
            <Command>
              <CommandInput placeholder="Search framework..." className="h-9" value={query} />
              <CommandList>
                <CommandEmpty>No framework found.</CommandEmpty>
                <CommandGroup>
                  {frameworks.map((f) => (
                    <CommandItem key={f.value} value={f.value}>
                      {f.label}
                      <Check className={value === f.value ? "ml-auto opacity-100" : "ml-auto opacity-0"} />
                    </CommandItem>
                  ))}
                </CommandGroup>
              </CommandList>
            </Command>
          </PopoverContent>
        </Popover>
      </div>
    </Page>
  )
}

function Calendars({ range }: { range: boolean }) {
  // Pinned so the screenshots do not move with the clock.
  const today = new Date(2026, 10, 14)
  const selected: DateRange = { from: new Date(2026, 10, 10), to: new Date(2026, 10, 17) }
  return (
    <Page title="Calendar" note={range ? "A range of days is selected." : "One day is selected; today is marked."}>
      {range ? (
        <Calendar mode="range" defaultMonth={today} today={today} selected={selected} className="rounded-md border shadow-sm" />
      ) : (
        <Calendar mode="single" defaultMonth={today} today={today} selected={new Date(2026, 10, 20)} className="rounded-md border shadow-sm" />
      )}
    </Page>
  )
}


// data-table-demo.tsx as it first draws, without TanStack: the columns' widths are the gallery's shares.
function DataTables() {
  const payments = [
    ["Success", "ken99@example.com", "$316.00"],
    ["Success", "abe45@example.com", "$242.00"],
    ["Processing", "monserrat44@example.com", "$837.00"],
    ["Success", "silas22@example.com", "$874.00"],
    ["Failed", "carmella@example.com", "$721.00"],
  ]
  return (
    <Page title="Data table" note="Filter, sort, select and page through rows.">
      <div className="w-full">
        <div className="flex items-center py-4">
          <Input placeholder="Filter emails..." className="max-w-sm" />
          <Button variant="outline" className="ml-auto">
            Columns <ChevronDown />
          </Button>
        </div>
        <div className="overflow-hidden rounded-md border">
          <Table className="table-fixed">
            <colgroup>
              <col className="w-8" />
              <col className="w-1/4" />
              <col className="w-1/2" />
              <col className="w-1/4" />
              <col className="w-12" />
            </colgroup>
            <TableHeader>
              <TableRow>
                <TableHead>
                  <Checkbox aria-label="Select all" />
                </TableHead>
                <TableHead>Status</TableHead>
                <TableHead>
                  <Button variant="ghost">
                    Email <ArrowUpDown />
                  </Button>
                </TableHead>
                <TableHead>
                  <div className="text-right">Amount</div>
                </TableHead>
                <TableHead />
              </TableRow>
            </TableHeader>
            <TableBody>
              {payments.map(([status, email, amount]) => (
                <TableRow key={email}>
                  <TableCell>
                    <Checkbox aria-label="Select row" />
                  </TableCell>
                  <TableCell>{status}</TableCell>
                  <TableCell>{email}</TableCell>
                  <TableCell>
                    <div className="text-right font-medium">{amount}</div>
                  </TableCell>
                  <TableCell>
                    <Button variant="ghost" className="h-8 w-8 p-0">
                      <MoreHorizontal />
                    </Button>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </div>
        <div className="flex items-center justify-end space-x-2 py-4">
          <div className="flex-1 text-sm text-muted-foreground">0 of 5 row(s) selected.</div>
          <div className="space-x-2">
            <Button variant="outline" size="sm" disabled>
              Previous
            </Button>
            <Button variant="outline" size="sm" disabled>
              Next
            </Button>
          </div>
        </div>
      </div>
    </Page>
  )
}

function DatePickers({ scene }: { scene: string }) {
  const today = new Date(2026, 10, 14)
  const day = new Date(2026, 10, 20)
  const range: DateRange = { from: new Date(2026, 10, 10), to: new Date(2026, 10, 17) }
  const many = scene === "date-picker-range"
  const presets = scene === "date-picker-presets"
  const single = <Calendar mode="single" defaultMonth={today} today={today} selected={day} />
  return (
    <Page title="Date picker" note="A button that opens a calendar.">
      <div>
        <Popover open>
          <PopoverTrigger asChild>
            <Button variant="outline" className={(many ? "w-[300px]" : "w-[240px]") + " justify-start text-left font-normal"}>
              <CalendarIcon />
              {many ? "Nov 10, 2026 - Nov 17, 2026" : "November 20th, 2026"}
            </Button>
          </PopoverTrigger>
          <PopoverContent align="start" className={presets ? "flex w-auto flex-col space-y-2 p-2" : "w-auto p-0"}>
            {presets && (
              <Select>
                <SelectTrigger className="w-full">
                  <SelectValue placeholder="Select" />
                </SelectTrigger>
              </Select>
            )}
            {many ? (
              <Calendar mode="range" defaultMonth={today} today={today} selected={range} numberOfMonths={2} />
            ) : presets ? (
              <div className="rounded-md border">{single}</div>
            ) : (
              single
            )}
          </PopoverContent>
        </Popover>
      </div>
    </Page>
  )
}

function NativeSelects() {
  return (
    <Page title="Native select" note="A styled system select (closed).">
      <div className="flex flex-col items-start gap-6">
        <NativeSelect className="w-[220px]">
          <NativeSelectOption value="">Select status</NativeSelectOption>
          <NativeSelectOption value="todo">Todo</NativeSelectOption>
          <NativeSelectOption value="done">Done</NativeSelectOption>
        </NativeSelect>
        <NativeSelect className="w-[220px]" size="sm">
          <NativeSelectOption value="">Select department</NativeSelectOption>
          <NativeSelectOptGroup label="Engineering"><NativeSelectOption value="frontend">Frontend</NativeSelectOption></NativeSelectOptGroup>
        </NativeSelect>
        <NativeSelect className="w-[220px]" aria-invalid="true">
          <NativeSelectOption value="">Select role</NativeSelectOption>
          <NativeSelectOption value="admin">Admin</NativeSelectOption>
        </NativeSelect>
        <NativeSelect className="w-[220px]" disabled>
          <NativeSelectOption value="">Disabled</NativeSelectOption>
        </NativeSelect>
      </div>
    </Page>
  )
}

const scrollTags = Array.from({ length: 50 }).map((_, i, a) => `v1.2.0-beta.${a.length - i}`)

function ScrollAreas() {
  return (
    <Page title="Scroll area" note="Vertical and horizontal, scroll bars always shown.">
      <div className="flex flex-col items-start gap-10">
        <ScrollArea type="always" className="h-72 w-48 rounded-md border">
          <div className="p-4">
            <h4 className="mb-4 text-sm leading-none font-medium">Tags</h4>
            {scrollTags.map((tag) => (
              <div key={tag}>
                <div className="text-sm">{tag}</div>
                <Separator className="my-2" />
              </div>
            ))}
          </div>
        </ScrollArea>
        <ScrollArea type="always" className="w-96 rounded-md border whitespace-nowrap">
          <div className="flex w-max space-x-4 p-4">
            {["Ornella Binni", "Tom Byrom", "Vladimir Malyavko"].map((artist) => (
              <figure key={artist} className="shrink-0">
                <div className="overflow-hidden rounded-md"><div className="h-[160px] w-[120px] bg-muted" /></div>
                <figcaption className="pt-2 text-xs text-muted-foreground">Photo by <span className="font-semibold text-foreground">{artist}</span></figcaption>
              </figure>
            ))}
          </div>
          <ScrollBar orientation="horizontal" />
        </ScrollArea>
      </div>
    </Page>
  )
}

function Resizables() {
  return (
    <Page title="Resizable" note="Nested panel groups with grips.">
      <ResizablePanelGroup orientation="horizontal" className="max-w-md rounded-lg border md:min-w-[450px]">
        <ResizablePanel defaultSize="50%">
          <div className="flex h-[200px] items-center justify-center p-6"><span className="font-semibold">One</span></div>
        </ResizablePanel>
        <ResizableHandle withHandle />
        <ResizablePanel defaultSize="50%">
          <ResizablePanelGroup orientation="vertical">
            <ResizablePanel defaultSize="25%"><div className="flex h-full items-center justify-center p-6"><span className="font-semibold">Two</span></div></ResizablePanel>
            <ResizableHandle withHandle />
            <ResizablePanel defaultSize="75%"><div className="flex h-full items-center justify-center p-6"><span className="font-semibold">Three</span></div></ResizablePanel>
          </ResizablePanelGroup>
        </ResizablePanel>
      </ResizablePanelGroup>
    </Page>
  )
}

function Carousels() {
  return (
    <Page title="Carousel" note="The first slide; previous is disabled.">
      <div className="px-12">
        <Carousel className="w-full max-w-xs">
          <CarouselContent>
            {Array.from({ length: 5 }).map((_, index) => (
              <CarouselItem key={index}>
                <div className="p-1">
                  <Card>
                    <CardContent className="flex aspect-square items-center justify-center p-6"><span className="text-4xl font-semibold">{index + 1}</span></CardContent>
                  </Card>
                </div>
              </CarouselItem>
            ))}
          </CarouselContent>
          <CarouselPrevious />
          <CarouselNext />
        </Carousel>
      </div>
    </Page>
  )
}


function Sonners({ types, dark }: { types: boolean; dark: boolean }) {
  useEffect(() => {
    toast.dismiss()
    if (types) {
      toast.success("Event has been created", { duration: Infinity })
      toast.info("Be at the area 10 minutes before the event time", { duration: Infinity })
      toast.warning("Event start time cannot be earlier than 8am", { duration: Infinity })
      toast.error("Event has not been created", { duration: Infinity })
    } else {
      toast("Event has been created", { description: "Sunday, December 03, 2023 at 9:00 AM", action: { label: "Undo", onClick: () => {} }, duration: Infinity })
    }
  }, [])
  return (
    <Page title="Sonner" note={types ? "Toast types, listed." : "A toast with a description and an action."}>
      <Toaster theme={dark ? "dark" : "light"} expand={types} position="bottom-right" />
    </Page>
  )
}


function OpenMobile() {
  const { setOpenMobile } = useSidebar()
  useEffect(() => setOpenMobile(true), [])
  return null
}

function Sidebars({ collapsed, variant = "sidebar", mobile = false }: { collapsed: boolean; variant?: "sidebar" | "floating" | "inset"; mobile?: boolean }) {
  const nav = [
    { title: "Home", icon: Home, active: true },
    { title: "Inbox", icon: InboxIcon, badge: "12" },
    { title: "Calendar", icon: CalendarGlyph },
    { title: "Search", icon: SearchIcon },
    { title: "Settings", icon: SettingsIcon },
  ]
  return (
    <SidebarProvider defaultOpen={!collapsed}>
      {mobile && <OpenMobile />}
      <Sidebar collapsible="icon" variant={variant}>
        <SidebarHeader>
          <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton size="lg">
                <div className="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground"><CommandIcon className="size-4" /></div>
                <div className="grid flex-1 text-left text-sm leading-tight"><span className="truncate font-medium">Acme Inc</span><span className="truncate text-xs">Enterprise</span></div>
              </SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Application</SidebarGroupLabel>
            <SidebarGroupContent>
              <SidebarMenu>
                {nav.map((item) => (
                  <SidebarMenuItem key={item.title}>
                    <SidebarMenuButton isActive={item.active} tooltip={item.title}><item.icon /><span>{item.title}</span></SidebarMenuButton>
                    {item.badge && <SidebarMenuBadge>{item.badge}</SidebarMenuBadge>}
                  </SidebarMenuItem>
                ))}
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
          <SidebarSeparator />
          <SidebarGroup>
            <SidebarGroupLabel>Projects</SidebarGroupLabel>
            <SidebarGroupContent>
              <SidebarMenu>
                <SidebarMenuItem>
                  <SidebarMenuButton><FolderKanban /><span>Design Engineering</span></SidebarMenuButton>
                  <SidebarMenuSub>
                    <SidebarMenuSubItem><SidebarMenuSubButton isActive><span>Overview</span></SidebarMenuSubButton></SidebarMenuSubItem>
                    <SidebarMenuSubItem><SidebarMenuSubButton><span>Releases</span></SidebarMenuSubButton></SidebarMenuSubItem>
                  </SidebarMenuSub>
                </SidebarMenuItem>
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>
          <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton size="lg">
                <div className="flex size-8 items-center justify-center rounded-lg bg-muted text-xs">CN</div>
                <div className="grid flex-1 text-left text-sm leading-tight"><span className="truncate font-medium">shadcn</span><span className="truncate text-xs">m@example.com</span></div>
                <ChevronsUpDown className="ml-auto size-4" />
              </SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarFooter>
      </Sidebar>
      <SidebarInset>
        <header className="flex h-12 items-center gap-2 border-b px-4">
          <SidebarTrigger className="-ml-1" />
          <Separator orientation="vertical" className="mr-2 h-4" />
          <span className="text-sm">Dashboard</span>
        </header>
        <div className="p-4 text-sm text-muted-foreground">The page content sits beside the sidebar.</div>
      </SidebarInset>
    </SidebarProvider>
  )
}


const chartData = [
  { month: "January", desktop: 186, mobile: 80 },
  { month: "February", desktop: 305, mobile: 200 },
  { month: "March", desktop: 237, mobile: 120 },
  { month: "April", desktop: 73, mobile: 190 },
  { month: "May", desktop: 209, mobile: 130 },
  { month: "June", desktop: 214, mobile: 140 },
]
const chartConfig = {
  desktop: { label: "Desktop", color: "#2563eb" },
  mobile: { label: "Mobile", color: "#60a5fa" },
} satisfies ChartConfig

function Charts({ kind }: { kind: "bar" | "line" | "area" }) {
  const grid = <CartesianGrid vertical={false} />
  const axis = <XAxis dataKey="month" tickLine={false} tickMargin={10} axisLine={false} tickFormatter={(value) => value.slice(0, 3)} />
  const legend = <ChartLegend content={<ChartLegendContent />} />
  const margin = { top: 70, left: kind === "bar" ? 0 : 12, right: kind === "bar" ? 0 : 12 }
  const notes = { bar: "A grouped bar chart with grid, axis, legend and the tooltip open on February.", line: "A line chart with natural curves, dots and the tooltip open on February.", area: "An area chart with natural curves and the tooltip open on February." }
  return (
    <Page title="Chart" note={notes[kind]}>
      <ChartContainer config={chartConfig} className="min-h-[200px] w-[450px]">
        {kind === "bar" ? (
          <BarChart accessibilityLayer data={chartData} margin={margin}>
            {grid}
            {axis}
            <ChartTooltip defaultIndex={1} content={<ChartTooltipContent />} isAnimationActive={false} />
            {legend}
            <Bar dataKey="desktop" fill="var(--color-desktop)" radius={4} isAnimationActive={false} />
            <Bar dataKey="mobile" fill="var(--color-mobile)" radius={4} isAnimationActive={false} />
          </BarChart>
        ) : kind === "line" ? (
          <LineChart accessibilityLayer data={chartData} margin={margin}>
            {grid}
            {axis}
            <ChartTooltip cursor={false} defaultIndex={1} content={<ChartTooltipContent />} isAnimationActive={false} />
            {legend}
            <Line dataKey="desktop" type="natural" stroke="var(--color-desktop)" strokeWidth={2} dot={{ fill: "var(--color-desktop)" }} isAnimationActive={false} />
            <Line dataKey="mobile" type="natural" stroke="var(--color-mobile)" strokeWidth={2} dot={{ fill: "var(--color-mobile)" }} isAnimationActive={false} />
          </LineChart>
        ) : (
          <AreaChart accessibilityLayer data={chartData} margin={margin}>
            {grid}
            {axis}
            <ChartTooltip cursor={false} defaultIndex={1} content={<ChartTooltipContent />} isAnimationActive={false} />
            {legend}
            <Area dataKey="desktop" type="natural" fill="var(--color-desktop)" fillOpacity={0.4} stroke="var(--color-desktop)" isAnimationActive={false} />
            <Area dataKey="mobile" type="natural" fill="var(--color-mobile)" fillOpacity={0.4} stroke="var(--color-mobile)" isAnimationActive={false} />
          </AreaChart>
        )}
      </ChartContainer>
    </Page>
  )
}

// The typography-*.tsx examples, with the gap of the gallery's column in place of their margins.
function Typography() {
  const cell = "border px-4 py-2 text-left [&[align=center]]:text-center [&[align=right]]:text-right"
  const rows = [
    ["Empty", "Overflowing"],
    ["Modest", "Satisfied"],
    ["Full", "Ecstatic"],
  ]
  const code = "relative rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold"
  return (
    <section className="flex flex-col gap-6">
      <h1 className="scroll-m-20 text-4xl font-extrabold tracking-tight">Taxing Laughter: The Joke Tax Chronicles</h1>
      <p className="text-xl text-muted-foreground">
        Once upon a time, in a far-off land, there was a very lazy king who spent all day lounging on his throne.
      </p>
      <h2 className="scroll-m-20 border-b pb-2 text-3xl font-semibold tracking-tight">The King's Plan</h2>
      <p className="leading-7">
        The king thought long and hard, and finally came up with{" "}
        <a href="#" className="font-medium text-primary underline underline-offset-4">
          a brilliant plan
        </a>
        : he would tax the jokes in the kingdom.
      </p>
      <blockquote className="border-l-2 pl-6 italic">
        "After all," he said, "everyone enjoys a good joke, so it's only fair that they should pay for the privilege."
      </blockquote>
      <h3 className="scroll-m-20 text-2xl font-semibold tracking-tight">The Joke Tax</h3>
      <p className="leading-7">The king's subjects were not amused. They grumbled and complained, but the king was firm:</p>
      <ul className="ml-6 list-disc [&>li:not(:first-child)]:mt-2">
        <li>1st level of puns: 5 gold coins</li>
        <li>2nd level of jokes: 10 gold coins</li>
        <li>3rd level of one-liners : 20 gold coins</li>
      </ul>
      <h4 className="scroll-m-20 text-xl font-semibold tracking-tight">The treasury</h4>
      <table className="w-full table-fixed">
        <thead>
          <tr className="m-0 border-t p-0 even:bg-muted">
            <th className={cell + " font-bold"}>King's Treasury</th>
            <th className={cell + " font-bold"}>People's happiness</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr key={row[0]} className="m-0 border-t p-0 even:bg-muted">
              <td className={cell}>{row[0]}</td>
              <td className={cell}>{row[1]}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="leading-7">
        Install it with <code className={code}>cargo add shadcn-ui-rs</code> today.
      </p>
      <code className={code + " self-start"}>@radix-ui/react-alert-dialog</code>
      <div className="text-lg font-semibold">Are you absolutely sure?</div>
      <small className="text-sm leading-none font-medium">Email address</small>
      <p className="text-sm text-muted-foreground">Enter your email address.</p>
    </section>
  )
}

function Chat() {
  const file = (title: string, description: string | null, props: object, actions = false) => (
    <Attachment {...props}>
      <AttachmentMedia>
        <FileText />
      </AttachmentMedia>
      <AttachmentContent>
        <AttachmentTitle>{title}</AttachmentTitle>
        {description && <AttachmentDescription>{description}</AttachmentDescription>}
      </AttachmentContent>
      {actions && (
        <AttachmentActions>
          <AttachmentAction aria-label="Remove">
            <X />
          </AttachmentAction>
        </AttachmentActions>
      )}
    </Attachment>
  )
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Chat</H1>
      <Group title="marker">
        <div className="flex w-full flex-col gap-4">
          <Marker>
            <MarkerIcon>
              <GitCommitHorizontal />
            </MarkerIcon>
            <MarkerContent>Switched to main</MarkerContent>
          </Marker>
          <Marker variant="separator">
            <MarkerContent>Today</MarkerContent>
          </Marker>
          <Marker variant="border">
            <MarkerIcon>
              <FileText />
            </MarkerIcon>
            <MarkerContent>Context compacted</MarkerContent>
          </Marker>
        </div>
      </Group>
      <Group title="bubble">
        <div className="flex w-full flex-col gap-3">
          {(["default", "secondary", "muted", "tinted", "outline", "destructive"] as const).map((variant) => (
            <Bubble key={variant} variant={variant}>
              <BubbleContent>{variant === "default" ? "Default: the reader's own words" : variant[0].toUpperCase() + variant.slice(1)}</BubbleContent>
            </Bubble>
          ))}
          <Bubble variant="muted">
            <BubbleContent>A bubble with a reaction under its end</BubbleContent>
            <BubbleReactions>
              <Heart className="size-3.5" />
            </BubbleReactions>
          </Bubble>
          <Bubble variant="ghost">
            <BubbleContent>Ghost takes the whole width, without a bubble around it.</BubbleContent>
          </Bubble>
        </div>
      </Group>
      <Group title="message">
        <MessageGroup>
          <Message>
            <MessageAvatar>
              <Avatar>
                <AvatarFallback>CN</AvatarFallback>
              </Avatar>
            </MessageAvatar>
            <MessageContent>
              <MessageHeader>shadcn</MessageHeader>
              <Bubble variant="muted">
                <BubbleContent>Did you see the new components? There are eight of them.</BubbleContent>
              </Bubble>
              <MessageFooter>Read 10:42</MessageFooter>
            </MessageContent>
          </Message>
          <Message align="end">
            <MessageAvatar>
              <Avatar>
                <AvatarFallback>ME</AvatarFallback>
              </Avatar>
            </MessageAvatar>
            <MessageContent>
              <Bubble align="end">
                <BubbleContent>Porting them now.</BubbleContent>
              </Bubble>
              <MessageFooter>Delivered</MessageFooter>
            </MessageContent>
          </Message>
        </MessageGroup>
      </Group>
      <Group title="attachment">
        <div className="flex w-full flex-col gap-3">
          {file("report-2026.pdf", "PDF · 2.4 MB", {}, true)}
          {file("scan.pdf", "Upload failed", { state: "error" }, true)}
          <div className="flex gap-2">
            {file("small.txt", "2 KB", { size: "sm" })}
            {file("tiny.txt", null, { size: "xs" })}
          </div>
          <AttachmentGroup>
            {file("one.pdf", "PDF · 1 MB", { orientation: "vertical" })}
            {file("two.pdf", "PDF · 1 MB", { orientation: "vertical" })}
          </AttachmentGroup>
        </div>
      </Group>
    </div>
  )
}

function Agent() {
  const line = (icon: ReactNode, title: string, props: object = {}, description?: string, end?: ReactNode) => (
    <TraceLine {...props}>
      <TraceIcon>{icon}</TraceIcon>
      <TraceTitle>{title}</TraceTitle>
      {description && <TraceDescription>{description}</TraceDescription>}
      {end && <TraceIcon>{end}</TraceIcon>}
    </TraceLine>
  )
  return (
    <div className="flex w-full flex-col gap-[18px]">
      <H1>Agent</H1>
      <Group title="trace">
        <Trace>
          {line(<CircleCheck />, "Thought for 5s")}
          {line(<CircleCheck />, "Ran git diff --stat", {}, "0.9s")}
          <TraceCollapsible defaultOpen>
            <TraceCollapsibleTrigger>{line(<CircleAlert />, "Failed to run pnpm install", { status: "error" })}</TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
              <CodeBlock size="sm" variant="destructive">
                <CodeBlockContent wrap>ERR_OUTDATED_LOCKFILE&nbsp; Cannot install because the lockfile is not up to date with package.json</CodeBlockContent>
              </CodeBlock>
            </TraceCollapsibleContent>
          </TraceCollapsible>
          {line(<Globe />, "Continuous integration", {}, undefined, <ArrowRight />)}
          {line(<FileText />, "Write the answer", { status: "pending" })}
        </Trace>
      </Group>
      <Group title="code block">
        <div className="flex w-full flex-col gap-3">
          <CodeBlock>
            <CodeBlockHeader>
              <CodeBlockTitle>
                <FileCode />
                src/main.rs
              </CodeBlockTitle>
              <CodeBlockActions>
                <CodeBlockCopyButton value="cargo run" />
              </CodeBlockActions>
            </CodeBlockHeader>
            <CodeBlockContent lineNumbers>
              <CodeBlockLine>{"fn main() {"}</CodeBlockLine>
              <CodeBlockLine variant="removed">{'    let name = "shadcn";'}</CodeBlockLine>
              <CodeBlockLine variant="added">{'    let name = "Rune";'}</CodeBlockLine>
              <CodeBlockLine />
              <CodeBlockLine variant="highlighted">{'    println!("Hello, {name}");'}</CodeBlockLine>
              <CodeBlockLine>{"}"}</CodeBlockLine>
            </CodeBlockContent>
          </CodeBlock>
          <CodeBlock size="sm">
            <CodeBlockContent>cargo add shadcn-ui-rs</CodeBlockContent>
            {/* Shown at rest here, as in the gallery: on the web it needs the mouse over the block. */}
            <CodeBlockActions className="opacity-100!">
              <CodeBlockCopyButton value="cargo run" />
            </CodeBlockActions>
          </CodeBlock>
          <CodeBlock>
            <CodeBlockContent>{"cargo run -p gallery\ncargo test"}</CodeBlockContent>
          </CodeBlock>
        </div>
      </Group>
      <Group title="questionnaire">
        <Questionnaire defaultItem="stack" shortcuts="letters">
          <QuestionnaireProgress />
          <QuestionnaireItem name="size">
            <QuestionnaireTitle>How large is the team?</QuestionnaireTitle>
          </QuestionnaireItem>
          <QuestionnaireItem name="stack" multiple>
            <QuestionnaireTitle>Which parts should be ported first?</QuestionnaireTitle>
            <QuestionnaireDescription>Pick as many as you like.</QuestionnaireDescription>
            <QuestionnaireChoices>
              <QuestionnaireChoice value="forms">Forms</QuestionnaireChoice>
              <QuestionnaireChoice value="chat">
                Chat
                <QuestionnaireChoiceDescription>Bubbles, markers and attachments</QuestionnaireChoiceDescription>
              </QuestionnaireChoice>
              <QuestionnaireInput name="stack" placeholder="Something else" />
            </QuestionnaireChoices>
            <QuestionnaireError />
          </QuestionnaireItem>
          <QuestionnaireItem name="theme">
            <QuestionnaireTitle>Which theme?</QuestionnaireTitle>
          </QuestionnaireItem>
          <QuestionnaireActions>
            <QuestionnairePrevious />
            <QuestionnaireSkip />
            <QuestionnaireNext />
            <QuestionnaireSubmit />
          </QuestionnaireActions>
        </Questionnaire>
      </Group>
    </div>
  )
}

function Scrollers() {
  return (
    <Page title="Message scroller" note="Open at its start, with the button that goes to the end.">
      <div className="h-[300px] w-[360px] overflow-hidden rounded-md border">
        <MessageScrollerProvider defaultScrollPosition="start">
          <MessageScroller>
            <MessageScrollerViewport>
              <MessageScrollerContent className="gap-4 p-4">
                {Array.from({ length: 12 }, (_, i) => i + 1).map((i) => (
                  <MessageScrollerItem key={i} messageId={String(i)}>
                    <Message align={i % 2 ? "start" : "end"}>
                      <MessageContent>
                        <Bubble align={i % 2 ? "start" : "end"} variant={i % 2 ? "muted" : "default"}>
                          <BubbleContent>Message number {i}</BubbleContent>
                        </Bubble>
                      </MessageContent>
                    </Message>
                  </MessageScrollerItem>
                ))}
              </MessageScrollerContent>
            </MessageScrollerViewport>
            <MessageScrollerButton />
          </MessageScroller>
        </MessageScrollerProvider>
      </div>
    </Page>
  )
}

export function App({ scene }: { scene: string | null }) {
  const show = (name: string) => !scene || scene === name
  return (
    <div className={scene?.startsWith("sidebar") ? "w-full" : "flex w-full flex-col gap-10 p-8"}>
      {show("buttons") && <Buttons />}
      {show("forms") && <Forms />}
      {show("inputs") && <Inputs />}
      {show("display") && <Display />}
      {show("blocks") && <Blocks />}
      {show("typography") && <Typography />}
      {show("chat") && <Chat />}
      {show("agent") && <Agent />}
      {show("message-scroller") && <Scrollers />}
      {show("controls") && <Controls />}
      {show("layout") && <Layout />}
      {show("popups") && <Popups />}
      {show("dialogs") && <Dialogs />}
      {show("alert") && <AlertDialogs small={false} />}
      {show("alert-sm") && <AlertDialogs small />}
      {show("sheet-right") && <Sheets side="right" />}
      {show("sheet-left") && <Sheets side="left" />}
      {show("sheet-top") && <Sheets side="top" />}
      {show("sheet-bottom") && <Sheets side="bottom" />}
      {show("hovercard") && <HoverCards />}
      {show("drawer-bottom") && <Drawers side="bottom" />}
      {show("drawer-right") && <Drawers side="right" />}
      {show("drawer-left") && <Drawers side="left" />}
      {show("drawer-top") && <Drawers side="top" />}
      {show("dropdown") && <Dropdowns checks={false} />}
      {show("dropdown-checks") && <Dropdowns checks />}
      {show("context") && <ContextMenus />}
      {show("menubar") && <Menubars />}
      {show("navmenu") && <NavMenus viewport />}
      {show("command") && <Commands />}
      {show("combobox") && <Comboboxes query="" />}
      {show("combobox-search") && <Comboboxes query="re" />}
      {show("calendar") && <Calendars range={false} />}
      {show("calendar-range") && <Calendars range />}
      {show("sonner") && <Sonners types={false} dark={document.documentElement.classList.contains("dark")} />}
      {show("sonner-types") && <Sonners types dark={document.documentElement.classList.contains("dark")} />}
      {show("chart") && <Charts kind="bar" />}
      {show("chart-line") && <Charts kind="line" />}
      {show("chart-area") && <Charts kind="area" />}
      {show("sidebar") && <Sidebars collapsed={false} />}
      {show("sidebar-icon") && <Sidebars collapsed />}
      {show("sidebar-floating") && <Sidebars collapsed={false} variant="floating" />}
      {show("sidebar-inset") && <Sidebars collapsed={false} variant="inset" />}
      {show("sidebar-mobile") && <Sidebars collapsed={false} mobile />}
      {show("data-table") && <DataTables />}
      {["date-picker", "date-picker-range", "date-picker-presets"].filter((s) => scene === s).map((s) => <DatePickers key={s} scene={s} />)}
      {show("nativeselect") && <NativeSelects />}
      {show("scrollarea") && <ScrollAreas />}
      {show("resizable") && <Resizables />}
      {show("carousel") && <Carousels />}
    </div>
  )
}
