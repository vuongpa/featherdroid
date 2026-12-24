ObjC.import('Cocoa')
ObjC.import('unistd')

const WIDTH = 460
const PUMP_SECONDS = 0.2
const EVERY_EVENT = 0xffffffff

function read(path) {
  const text = $.NSString.stringWithContentsOfFileEncodingError(path, $.NSUTF8StringEncoding, null)
  return text.isNil() ? null : ObjC.unwrap(text).split('\n')
}

function sizeOf(path) {
  const attributes = $.NSFileManager.defaultManager.attributesOfItemAtPathError(path, null)
  return attributes.isNil() ? 0 : Number(ObjC.unwrap(attributes.objectForKey('NSFileSize')))
}

function megabytes(bytes) {
  return Math.round(bytes / 1000000) + ' MB'
}

function label(window, y) {
  const field = $.NSTextField.labelWithString('')
  field.frame = $.NSMakeRect(20, y, WIDTH - 40, 20)
  window.contentView.addSubview(field)
  return field
}

function cancel(marker, parent) {
  $('cancelled').writeToFileAtomicallyEncodingError(marker, true, $.NSUTF8StringEncoding, null)
  $.NSTask.launchedTaskWithLaunchPathArguments('/usr/bin/pkill', ['-P', String(parent), '-x', 'curl|unzip'])
}

function run(argv) {
  const statusPath = argv[0]
  const cancelPath = argv[1]
  const iconPath = argv[2]
  const parent = $.getppid()

  const app = $.NSApplication.sharedApplication
  app.setActivationPolicy($.NSApplicationActivationPolicyRegular)
  if (iconPath) {
    app.applicationIconImage = $.NSImage.alloc.initWithContentsOfFile(iconPath)
  }

  const window = $.NSWindow.alloc.initWithContentRectStyleMaskBackingDefer(
    $.NSMakeRect(0, 0, WIDTH, 120),
    $.NSWindowStyleMaskTitled | $.NSWindowStyleMaskClosable | $.NSWindowStyleMaskMiniaturizable,
    $.NSBackingStoreBuffered,
    false
  )
  window.title = 'Featherdroid'
  window.releasedWhenClosed = false
  const message = label(window, 76)
  const bar = $.NSProgressIndicator.alloc.initWithFrame($.NSMakeRect(20, 48, WIDTH - 40, 20))
  bar.minValue = 0
  bar.maxValue = 100
  window.contentView.addSubview(bar)
  const detail = label(window, 18)

  app.finishLaunching
  window.center
  window.makeKeyAndOrderFront(null)
  app.activateIgnoringOtherApps(true)

  while (parent !== 1 && $.getppid() === parent) {
    const status = read(statusPath)
    if (status === null) {
      return
    }
    if (!window.isVisible && !window.isMiniaturized && !app.isHidden) {
      cancel(cancelPath, parent)
      return
    }
    const done = Number(status[1])
    const total = Number(status[2])
    const file = status[3]
    message.stringValue = status[0]
    if (total > 0) {
      const current = done + (file ? sizeOf(file) : 0)
      bar.indeterminate = false
      bar.doubleValue = (100 * current) / total
      detail.stringValue = megabytes(current) + ' of ' + megabytes(total)
    } else {
      bar.indeterminate = true
      bar.startAnimation(null)
      detail.stringValue = ''
    }
    const until = $.NSDate.dateWithTimeIntervalSinceNow(PUMP_SECONDS)
    for (;;) {
      const event = app.nextEventMatchingMaskUntilDateInModeDequeue(EVERY_EVENT, until, $.NSDefaultRunLoopMode, true)
      if (event.isNil()) {
        break
      }
      app.sendEvent(event)
    }
  }
}
