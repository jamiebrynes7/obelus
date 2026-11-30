import AppKit
import UserNotifications

func record(_ s: String) {
    let url = URL(fileURLWithPath: "/tmp/obelus-spike/gui.log")
    let line = (s + "\n").data(using: .utf8)!
    if let h = try? FileHandle(forWritingTo: url) { h.seekToEndOfFile(); h.write(line); h.closeFile() } else { try? line.write(to: url) }
}

final class Delegate: NSObject, NSApplicationDelegate, UNUserNotificationCenterDelegate {
    func applicationWillFinishLaunching(_ n: Notification) {
        UNUserNotificationCenter.current().delegate = self
        record("gui launched pid \(getpid())")
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound]) { granted, err in
            record("gui auth granted=\(granted) err=\(String(describing: err))")
            let content = UNMutableNotificationContent()
            content.title = "obelus spike (from GUI)"
            content.userInfo = ["url": "obelus://session/gui"]
            let request = UNNotificationRequest(identifier: "gui-\(getpid())", content: content, trigger: nil)
            UNUserNotificationCenter.current().add(request) { err in record("gui add err=\(String(describing: err))") }
        }
    }
    func userNotificationCenter(_ c: UNUserNotificationCenter, didReceive r: UNNotificationResponse, withCompletionHandler done: @escaping () -> Void) {
        record("gui received click id=\(r.notification.request.identifier) url=\(r.notification.request.content.userInfo["url"] ?? "nil")")
        done()
    }
}

let app = NSApplication.shared
let delegate = Delegate()
app.delegate = delegate
app.run()
