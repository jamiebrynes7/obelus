import Foundation
import UserNotifications

func log(_ s: String) { FileHandle.standardError.write((s + "\n").data(using: .utf8)!) }

log("bundle.main path=\(Bundle.main.bundlePath) id=\(Bundle.main.bundleIdentifier ?? "nil")")
let center = UNUserNotificationCenter.current()
let done = DispatchSemaphore(value: 0)
center.requestAuthorization(options: [.alert, .sound]) { granted, err in
    log("requestAuthorization granted=\(granted) err=\(String(describing: err))")
    center.getNotificationSettings { s in
        log("authorizationStatus=\(s.authorizationStatus.rawValue) alertSetting=\(s.alertSetting.rawValue)")
        let content = UNMutableNotificationContent()
        content.title = "obelus spike"
        content.body = "posted by \(CommandLine.arguments[0]) pid \(getpid())"
        content.userInfo = ["url": "obelus://session/spike"]
        let req = UNNotificationRequest(identifier: "spike-\(getpid())", content: content, trigger: nil)
        center.add(req) { err in
            log("add err=\(String(describing: err))")
            DispatchQueue.global().asyncAfter(deadline: .now() + 1) {
                center.getDeliveredNotifications { ns in
                    log("delivered=\(ns.map { $0.request.identifier })")
                    done.signal()
                }
            }
        }
    }
}
_ = done.wait(timeout: .now() + 600)
log("exit")
