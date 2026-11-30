import Foundation
import UserNotifications

func log(_ s: String) { FileHandle.standardError.write((s + "\n").data(using: .utf8)!) }

final class ClickHandler: NSObject, UNUserNotificationCenterDelegate {
    func userNotificationCenter(_ c: UNUserNotificationCenter, didReceive r: UNNotificationResponse, withCompletionHandler done: @escaping () -> Void) {
        log("daemon received click id=\(r.notification.request.identifier) url=\(r.notification.request.content.userInfo["url"] ?? "nil")")
        done()
    }
}

let handler = ClickHandler()
let center = UNUserNotificationCenter.current()
center.delegate = handler
log("daemon pid \(getpid()) bundle=\(Bundle.main.bundleIdentifier ?? "nil")")
let content = UNMutableNotificationContent()
content.title = "obelus spike (long-lived daemon)"
content.userInfo = ["url": "obelus://session/daemon"]
center.add(UNNotificationRequest(identifier: "daemon-\(getpid())", content: content, trigger: nil)) { err in
    log("add err=\(String(describing: err))")
}
DispatchQueue.main.asyncAfter(deadline: .now() + 600) { exit(0) }
dispatchMain()
