export type Locale = 'en' | 'fa';

export interface Dictionary {
  appName: string;
  tagline: string;
  skipToContent: string;
  languageToggle: string;
  signIn: string;
  signUp: string;
  email: string;
  password: string;
  displayName: string;
  submitSignIn: string;
  submitSignUp: string;
  signOut: string;
  organizations: string;
  rooms: string;
  newRoom: string;
  roomTitle: string;
  roomMode: string;
  modeInteractive: string;
  modeClassroom: string;
  modeWebinar: string;
  createRoomBtn: string;
  cancel: string;
  startRoom: string;
  joinRoom: string;
  endRoom: string;
  liveBadge: string;
  scheduledBadge: string;
  endedBadge: string;
  preJoinTitle: string;
  cameraLabel: string;
  micLabel: string;
  micLevel: string;
  enterRoom: string;
  backToDashboard: string;
  toggleMic: string;
  toggleCam: string;
  shareScreen: string;
  stopSharing: string;
  raiseHand: string;
  lowerHand: string;
  leaveRoom: string;
  participantsTab: string;
  chatTab: string;
  filesTab: string;
  chatPlaceholder: string;
  send: string;
  approveSpeak: string;
  denySpeak: string;
  kickParticipant: string;
  uploadFile: string;
  download: string;
  mediaNodes: string;
  noRoomsYet: string;
  receiveOnlyNotice: string;
  connectingMedia: string;
}

export const TRANSLATIONS: Record<Locale, Dictionary> = {
  en: {
    appName: 'Roomly',
    tagline: 'Low-Latency Distributed Classrooms & Video Conferencing',
    skipToContent: 'Skip to main content',
    languageToggle: 'فارسی (RTL)',
    signIn: 'Sign in',
    signUp: 'Create account',
    email: 'Email address',
    password: 'Password',
    displayName: 'Full name',
    submitSignIn: 'Sign in to Roomly',
    submitSignUp: 'Create Roomly account',
    signOut: 'Sign out',
    organizations: 'Workspace',
    rooms: 'Rooms',
    newRoom: 'New room',
    roomTitle: 'Room title',
    roomMode: 'Room mode',
    modeInteractive: 'Interactive Meeting',
    modeClassroom: 'Large Classroom',
    modeWebinar: 'Webinar',
    createRoomBtn: 'Create room',
    cancel: 'Cancel',
    startRoom: 'Start session',
    joinRoom: 'Join',
    endRoom: 'End session',
    liveBadge: 'LIVE',
    scheduledBadge: 'Scheduled',
    endedBadge: 'Ended',
    preJoinTitle: 'Pre-join device check',
    cameraLabel: 'Camera',
    micLabel: 'Microphone',
    micLevel: 'Input level',
    enterRoom: 'Enter room',
    backToDashboard: 'Back to dashboard',
    toggleMic: 'Mic',
    toggleCam: 'Camera',
    shareScreen: 'Share screen',
    stopSharing: 'Stop sharing',
    raiseHand: 'Raise hand',
    lowerHand: 'Lower hand',
    leaveRoom: 'Leave',
    participantsTab: 'People',
    chatTab: 'Chat',
    filesTab: 'Files',
    chatPlaceholder: 'Write a message…',
    send: 'Send',
    approveSpeak: 'Allow speak',
    denySpeak: 'Deny',
    kickParticipant: 'Remove',
    uploadFile: 'Upload file',
    download: 'Download',
    mediaNodes: 'Media Nodes',
    noRoomsYet: 'No rooms created yet. Start by creating a classroom or meeting.',
    receiveOnlyNotice: 'Receive-only mode: raise your hand to request speaking permission.',
    connectingMedia: 'Connecting to Media SFU…',
  },
  fa: {
    appName: 'روملی',
    tagline: 'پلتفرم توزیع‌شده کلاس آنلاین و ویدئوکنفرانس کم‌تأخیر',
    skipToContent: 'پرش به محتوای اصلی',
    languageToggle: 'English (LTR)',
    signIn: 'ورود',
    signUp: 'ساخت حساب',
    email: 'ایمیل',
    password: 'رمز عبور',
    displayName: 'نام و نام خانوادگی',
    submitSignIn: 'ورود به روملی',
    submitSignUp: 'ایجاد حساب کاربری',
    signOut: 'خروج',
    organizations: 'فضای کاری',
    rooms: 'اتاق‌ها',
    newRoom: 'اتاق جدید',
    roomTitle: 'عنوان اتاق',
    roomMode: 'حالت اتاق',
    modeInteractive: 'جلسه تعاملی',
    modeClassroom: 'کلاس بزرگ',
    modeWebinar: 'وبینار',
    createRoomBtn: 'ایجاد اتاق',
    cancel: 'انصراف',
    startRoom: 'شروع جلسه',
    joinRoom: 'ورود به اتاق',
    endRoom: 'پایان جلسه',
    liveBadge: 'زنده',
    scheduledBadge: 'زمان‌بندی‌شده',
    endedBadge: 'پایان‌یافته',
    preJoinTitle: 'بررسی صدا و تصویر پیش از ورود',
    cameraLabel: 'دوربین',
    micLabel: 'میکروفون',
    micLevel: 'سطح ورودی صدا',
    enterRoom: 'ورود به کلاس',
    backToDashboard: 'بازگشت به داشبورد',
    toggleMic: 'میکروفون',
    toggleCam: 'دوربین',
    shareScreen: 'اشتراک صفحه',
    stopSharing: 'توقف اشتراک',
    raiseHand: 'بالا بردن دست',
    lowerHand: 'پایین آوردن دست',
    leaveRoom: 'خروج',
    participantsTab: 'شرکت‌کنندگان',
    chatTab: 'گفتگو',
    filesTab: 'فایل‌ها',
    chatPlaceholder: 'پیام خود را بنویسید…',
    send: 'ارسال',
    approveSpeak: 'اجازه صحبت',
    denySpeak: 'رد درخواست',
    kickParticipant: 'حذف',
    uploadFile: 'بارگذاری فایل',
    download: 'دانلود',
    mediaNodes: 'گره‌های رسانه',
    noRoomsYet: 'هنوز اتاقی ساخته نشده است. یک کلاس یا جلسه جدید بسازید.',
    receiveOnlyNotice: 'حالت دریافت‌کننده: برای درخواست صحبت دست خود را بالا ببرید.',
    connectingMedia: 'در حال اتصال به سرور رسانه…',
  },
};

export function applyDocumentDirection(locale: Locale): void {
  document.documentElement.lang = locale;
  document.documentElement.dir = locale === 'fa' ? 'rtl' : 'ltr';
}
