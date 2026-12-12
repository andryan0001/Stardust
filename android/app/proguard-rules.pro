-keepattributes *Annotation*
-keepattributes SourceFile,LineNumberTable
-renamesourcefileattribute SourceFile

-keep class com.aicompanion.settings.SettingsManager { *; }
-keep class com.aicompanion.network.ApiClient { *; }
-keep class com.aicompanion.util.AppLogger { *; }
-keep class com.aicompanion.persona.PersonaManager { *; }
-keep class com.aicompanion.persona.Persona { *; }
-keep class com.aicompanion.migration.DataMigrationManager { *; }

-keep class androidx.security.crypto.** { *; }

-keepclassmembers class * {
    public <init>(...);
}

-keepclassmembers class com.aicompanion.models.** {
    *;
}

-keepclassmembers class com.aicompanion.persona.Persona$Companion {
    *;
}

-keepclassmembers class com.aicompanion.settings.ScheduledWake {
    *;
}

-keepclassmembers class com.aicompanion.groupchat.GroupChat {
    *;
}

-keepclassmembers class com.aicompanion.groupchat.GroupMessage {
    *;
}

-keepclassmembers class com.aicompanion.moments.Moment {
    *;
}

-keepclassmembers class com.aicompanion.moments.Comment {
    *;
}

-keepclassmembers class com.aicompanion.diary.DiaryEntry {
    *;
}

-keep class org.json.JSONObject
-keep class org.json.JSONArray

-assumenosideeffects class android.util.Log {
    public static *** d(...);
    public static *** v(...);
    public static *** i(...);
}

# === WebView @JavascriptInterface 桥接（Live2D & 像素小镇） ===
-keepattributes JavascriptInterface,Signature,InnerClasses,EnclosingMethod
-keepclassmembers class * {
    @android.webkit.JavascriptInterface <methods>;
}
-keep class com.aicompanion.game.engine.JsBridge { *; }
-keep class com.aicompanion.live2d.Live2DWebView$Live2DBridge { *; }

# === 枚举与反射字段/构造器 ===
-keepclassmembers enum * {
    public static **[] values();
    public static ** valueOf(java.lang.String);
}
-keep class com.aicompanion.calendar.CalendarManager { *; }
-keep class com.aicompanion.calendar.FestivalEvent { *; }
-keep public class * extends android.view.View {
    public <init>(android.content.Context);
    public <init>(android.content.Context, android.util.AttributeSet);
    public <init>(android.content.Context, android.util.AttributeSet, int);
}

# === JNI 与本地 AI 推理框架 ===
-keep class com.k2fsa.sherpa.onnx.** { *; }
-dontwarn com.k2fsa.sherpa.**
-keep class ai.onnxruntime.** { *; }
-dontwarn ai.onnxruntime.**
-keep class org.tensorflow.lite.** { *; }
-dontwarn org.tensorflow.lite.**
-keep class com.google.mlkit.** { *; }
-dontwarn com.google.mlkit.**

# === Shizuku 与 BouncyCastle TLS 1.3 / SPAKE 配对 ===
-keep class rikka.shizuku.** { *; }
-keep class moe.shizuku.** { *; }
-dontwarn rikka.shizuku.**
-dontwarn moe.shizuku.**

-keep class org.bouncycastle.** { *; }
-dontwarn org.bouncycastle.**
-dontwarn javax.naming.**
-dontwarn javax.security.**
-dontwarn java.awt.**

# === Embedded HTTP / Network ===
-keep class fi.iki.elonen.** { *; }
-dontwarn okhttp3.**
-dontwarn okio.**
-dontwarn org.conscrypt.**
