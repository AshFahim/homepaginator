/** Allowlisted shortcut icons (names validated by both frontend and backend). */
import type { Component } from 'svelte';
import GlobeIcon from '@lucide/svelte/icons/globe';
import LinkIcon from '@lucide/svelte/icons/link';
import MailIcon from '@lucide/svelte/icons/mail';
import InboxIcon from '@lucide/svelte/icons/inbox';
import CalendarIcon from '@lucide/svelte/icons/calendar';
import CalendarDaysIcon from '@lucide/svelte/icons/calendar-days';
import ClockIcon from '@lucide/svelte/icons/clock';
import BookOpenIcon from '@lucide/svelte/icons/book-open';
import BookIcon from '@lucide/svelte/icons/book';
import BookmarkIcon from '@lucide/svelte/icons/bookmark';
import CodeIcon from '@lucide/svelte/icons/code';
import CodeXmlIcon from '@lucide/svelte/icons/code-xml';
import TerminalIcon from '@lucide/svelte/icons/terminal';
import GitBranchIcon from '@lucide/svelte/icons/git-branch';
import ServerIcon from '@lucide/svelte/icons/server';
import DatabaseIcon from '@lucide/svelte/icons/database';
import CloudIcon from '@lucide/svelte/icons/cloud';
import CpuIcon from '@lucide/svelte/icons/cpu';
import BugIcon from '@lucide/svelte/icons/bug';
import RocketIcon from '@lucide/svelte/icons/rocket';
import NewspaperIcon from '@lucide/svelte/icons/newspaper';
import RssIcon from '@lucide/svelte/icons/rss';
import MusicIcon from '@lucide/svelte/icons/music';
import HeadphonesIcon from '@lucide/svelte/icons/headphones';
import FilmIcon from '@lucide/svelte/icons/film';
import TvIcon from '@lucide/svelte/icons/tv';
import Gamepad2Icon from '@lucide/svelte/icons/gamepad-2';
import CameraIcon from '@lucide/svelte/icons/camera';
import ImageIcon from '@lucide/svelte/icons/image';
import PaletteIcon from '@lucide/svelte/icons/palette';
import PenToolIcon from '@lucide/svelte/icons/pen-tool';
import ShoppingCartIcon from '@lucide/svelte/icons/shopping-cart';
import ShoppingBagIcon from '@lucide/svelte/icons/shopping-bag';
import CreditCardIcon from '@lucide/svelte/icons/credit-card';
import WalletIcon from '@lucide/svelte/icons/wallet';
import BanknoteIcon from '@lucide/svelte/icons/banknote';
import ChartLineIcon from '@lucide/svelte/icons/chart-line';
import ChartPieIcon from '@lucide/svelte/icons/chart-pie';
import BriefcaseIcon from '@lucide/svelte/icons/briefcase';
import Building2Icon from '@lucide/svelte/icons/building-2';
import GraduationCapIcon from '@lucide/svelte/icons/graduation-cap';
import SchoolIcon from '@lucide/svelte/icons/school';
import LibraryIcon from '@lucide/svelte/icons/library';
import NotebookPenIcon from '@lucide/svelte/icons/notebook-pen';
import FileTextIcon from '@lucide/svelte/icons/file-text';
import FolderIcon from '@lucide/svelte/icons/folder';
import HardDriveIcon from '@lucide/svelte/icons/hard-drive';
import MessageCircleIcon from '@lucide/svelte/icons/message-circle';
import MessagesSquareIcon from '@lucide/svelte/icons/messages-square';
import UsersIcon from '@lucide/svelte/icons/users';
import UserIcon from '@lucide/svelte/icons/user';
import HeartIcon from '@lucide/svelte/icons/heart';
import StarIcon from '@lucide/svelte/icons/star';
import HomeIcon from '@lucide/svelte/icons/home';
import MapIcon from '@lucide/svelte/icons/map';
import MapPinIcon from '@lucide/svelte/icons/map-pin';
import PlaneIcon from '@lucide/svelte/icons/plane';
import CarIcon from '@lucide/svelte/icons/car';
import TrainFrontIcon from '@lucide/svelte/icons/train-front';
import UtensilsIcon from '@lucide/svelte/icons/utensils';
import CoffeeIcon from '@lucide/svelte/icons/coffee';
import DumbbellIcon from '@lucide/svelte/icons/dumbbell';
import SunIcon from '@lucide/svelte/icons/sun';
import MoonIcon from '@lucide/svelte/icons/moon';
import CloudSunIcon from '@lucide/svelte/icons/cloud-sun';
import SearchIcon from '@lucide/svelte/icons/search';
import SettingsIcon from '@lucide/svelte/icons/settings';
import ShieldIcon from '@lucide/svelte/icons/shield';
import LockIcon from '@lucide/svelte/icons/lock';
import KeyIcon from '@lucide/svelte/icons/key';
import WrenchIcon from '@lucide/svelte/icons/wrench';
import HammerIcon from '@lucide/svelte/icons/hammer';
import LightbulbIcon from '@lucide/svelte/icons/lightbulb';
import SparklesIcon from '@lucide/svelte/icons/sparkles';
import ZapIcon from '@lucide/svelte/icons/zap';
import FlameIcon from '@lucide/svelte/icons/flame';
import LeafIcon from '@lucide/svelte/icons/leaf';
import TrophyIcon from '@lucide/svelte/icons/trophy';
import GiftIcon from '@lucide/svelte/icons/gift';
import PhoneIcon from '@lucide/svelte/icons/phone';
import VideoIcon from '@lucide/svelte/icons/video';
import MicIcon from '@lucide/svelte/icons/mic';
import PodcastIcon from '@lucide/svelte/icons/podcast';
import MonitorIcon from '@lucide/svelte/icons/monitor';
import SmartphoneIcon from '@lucide/svelte/icons/smartphone';
import TabletIcon from '@lucide/svelte/icons/tablet';
import LaptopIcon from '@lucide/svelte/icons/laptop';
import WifiIcon from '@lucide/svelte/icons/wifi';
import BoxIcon from '@lucide/svelte/icons/box';
import PackageIcon from '@lucide/svelte/icons/package';
import GitMergeIcon from '@lucide/svelte/icons/git-merge';
import PlayIcon from '@lucide/svelte/icons/play';
import Share2Icon from '@lucide/svelte/icons/share-2';
import AtSignIcon from '@lucide/svelte/icons/at-sign';
import MessageSquareIcon from '@lucide/svelte/icons/message-square';
import HashIcon from '@lucide/svelte/icons/hash';
import ListTodoIcon from '@lucide/svelte/icons/list-todo';
import CheckSquareIcon from '@lucide/svelte/icons/check-square';
import ClipboardIcon from '@lucide/svelte/icons/clipboard';
import KanbanIcon from '@lucide/svelte/icons/kanban';
import LayoutDashboardIcon from '@lucide/svelte/icons/layout-dashboard';
import BotIcon from '@lucide/svelte/icons/bot';
import BrainIcon from '@lucide/svelte/icons/brain';
import AtomIcon from '@lucide/svelte/icons/atom';
import FlaskConicalIcon from '@lucide/svelte/icons/flask-conical';

export const ICON_COMPONENTS: Record<string, Component> = {
	globe: GlobeIcon,
	link: LinkIcon,
	mail: MailIcon,
	inbox: InboxIcon,
	calendar: CalendarIcon,
	'calendar-days': CalendarDaysIcon,
	clock: ClockIcon,
	'book-open': BookOpenIcon,
	book: BookIcon,
	bookmark: BookmarkIcon,
	code: CodeIcon,
	'code-xml': CodeXmlIcon,
	terminal: TerminalIcon,
	'git-branch': GitBranchIcon,
	server: ServerIcon,
	database: DatabaseIcon,
	cloud: CloudIcon,
	cpu: CpuIcon,
	bug: BugIcon,
	rocket: RocketIcon,
	newspaper: NewspaperIcon,
	rss: RssIcon,
	music: MusicIcon,
	headphones: HeadphonesIcon,
	film: FilmIcon,
	tv: TvIcon,
	'gamepad-2': Gamepad2Icon,
	camera: CameraIcon,
	image: ImageIcon,
	palette: PaletteIcon,
	'pen-tool': PenToolIcon,
	'shopping-cart': ShoppingCartIcon,
	'shopping-bag': ShoppingBagIcon,
	'credit-card': CreditCardIcon,
	wallet: WalletIcon,
	banknote: BanknoteIcon,
	'chart-line': ChartLineIcon,
	'chart-pie': ChartPieIcon,
	briefcase: BriefcaseIcon,
	'building-2': Building2Icon,
	'graduation-cap': GraduationCapIcon,
	school: SchoolIcon,
	library: LibraryIcon,
	'notebook-pen': NotebookPenIcon,
	'file-text': FileTextIcon,
	folder: FolderIcon,
	'hard-drive': HardDriveIcon,
	'message-circle': MessageCircleIcon,
	'messages-square': MessagesSquareIcon,
	users: UsersIcon,
	user: UserIcon,
	heart: HeartIcon,
	star: StarIcon,
	home: HomeIcon,
	map: MapIcon,
	'map-pin': MapPinIcon,
	plane: PlaneIcon,
	car: CarIcon,
	'train-front': TrainFrontIcon,
	utensils: UtensilsIcon,
	coffee: CoffeeIcon,
	dumbbell: DumbbellIcon,
	sun: SunIcon,
	moon: MoonIcon,
	'cloud-sun': CloudSunIcon,
	search: SearchIcon,
	settings: SettingsIcon,
	shield: ShieldIcon,
	lock: LockIcon,
	key: KeyIcon,
	wrench: WrenchIcon,
	hammer: HammerIcon,
	lightbulb: LightbulbIcon,
	sparkles: SparklesIcon,
	zap: ZapIcon,
	flame: FlameIcon,
	leaf: LeafIcon,
	trophy: TrophyIcon,
	gift: GiftIcon,
	phone: PhoneIcon,
	video: VideoIcon,
	mic: MicIcon,
	podcast: PodcastIcon,
	monitor: MonitorIcon,
	smartphone: SmartphoneIcon,
	tablet: TabletIcon,
	laptop: LaptopIcon,
	wifi: WifiIcon,
	box: BoxIcon,
	package: PackageIcon,
	'git-merge': GitMergeIcon,
	play: PlayIcon,
	'share-2': Share2Icon,
	'at-sign': AtSignIcon,
	'message-square': MessageSquareIcon,
	hash: HashIcon,
	'list-todo': ListTodoIcon,
	'check-square': CheckSquareIcon,
	clipboard: ClipboardIcon,
	kanban: KanbanIcon,
	'layout-dashboard': LayoutDashboardIcon,
	bot: BotIcon,
	brain: BrainIcon,
	atom: AtomIcon,
	'flask-conical': FlaskConicalIcon
};
