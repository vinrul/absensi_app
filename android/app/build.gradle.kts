import groovy.json.JsonSlurper
import java.io.File
import java.io.FileInputStream
import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
}

// Signing release dibaca dari android/keystore.properties (tidak di-commit).
// Tanpa berkas itu build debug tetap berjalan dan release dihasilkan tanpa tanda tangan.
val keystorePropertiesFile = rootProject.file("keystore.properties")
val keystoreProperties = Properties().apply {
    if (keystorePropertiesFile.exists()) {
        FileInputStream(keystorePropertiesFile).use { load(it) }
    }
}

// Konfigurasi Firebase per lingkungan dibaca dari berkas google-services.json
// yang sudah disediakan (produksi: google-services.json, staging:
// staging-google-services.json). Nilainya dimasukkan ke BuildConfig agar
// Firebase diinisialisasi manual tanpa plugin google-services (build debug
// memakai applicationId .debug yang tidak terdaftar di Firebase).
fun bacaFirebase(berkas: File): Map<String, String> {
    if (!berkas.exists()) return emptyMap()
    val akar = runCatching { JsonSlurper().parse(berkas) as? Map<*, *> }.getOrNull() ?: return emptyMap()
    val info = akar["project_info"] as? Map<*, *> ?: emptyMap<String, Any>()
    val klien = (akar["client"] as? List<*>)?.firstOrNull() as? Map<*, *> ?: emptyMap<String, Any>()
    val infoKlien = klien["client_info"] as? Map<*, *> ?: emptyMap<String, Any>()
    val apiKey = ((klien["api_key"] as? List<*>)?.firstOrNull() as? Map<*, *>)
        ?.get("current_key") as? String ?: ""
    return mapOf(
        "apiKey" to apiKey,
        "appId" to (infoKlien["mobilesdk_app_id"] as? String ?: ""),
        "senderId" to (info["project_number"] as? String ?: ""),
        "projectId" to (info["project_id"] as? String ?: "")
    )
}

fun teksBuildConfig(nilai: String?): String =
    "\"" + nilai.orEmpty().replace("\\", "\\\\").replace("\"", "\\\"") + "\""

val firebaseProduksi = bacaFirebase(rootProject.file("google-services.json"))
val firebaseStaging = bacaFirebase(rootProject.file("staging-google-services.json"))

if (keystorePropertiesFile.exists()) {
    val wajib = listOf("storeFile", "storePassword", "keyAlias", "keyPassword")
    val kosong = wajib.filter { keystoreProperties.getProperty(it).isNullOrBlank() }
    if (kosong.isNotEmpty()) {
        error("android/keystore.properties belum lengkap: ${kosong.joinToString(", ")}")
    }
}

android {
    namespace = "id.polri.poldabali.kinerja"
    compileSdk = 36

    defaultConfig {
        // Identitas Play Store memakai domain pengembang, bukan nama instansi.
        applicationId = "id.jagradewata.siapbali"
        minSdk = 26
        targetSdk = 36
        versionCode = 8
        versionName = "1.6.0"
    }

    // Dua lingkungan build:
    //  - produksi : release memakai https://absensi.jagradewata.id
    //  - staging  : release memakai https://absensi-staging.vinrul.my.id
    //               (applicationId .staging agar bisa terpasang berdampingan)
    // Debug produksi tetap memakai emulator; debug staging memakai server staging.
    // Untuk HP fisik/local server, timpa dengan:
    // -PalamatDebug=http://<ip-pc>:8080/api/v1/
    val alamatDebugProperti = (project.findProperty("alamatDebug") as? String)
        ?.trim()
        ?.takeIf { it.isNotEmpty() }
    flavorDimensions += "lingkungan"
    productFlavors {
        create("produksi") {
            dimension = "lingkungan"
            buildConfigField(
                "String",
                "ALAMAT_SERVER",
                "\"https://absensi.jagradewata.id/api/v1/\""
            )
            buildConfigField(
                "String",
                "ALAMAT_DEBUG",
                "\"${alamatDebugProperti ?: "http://10.0.2.2:8080/api/v1/"}\""
            )
            buildConfigField("String", "FIREBASE_API_KEY", teksBuildConfig(firebaseProduksi["apiKey"]))
            buildConfigField("String", "FIREBASE_APP_ID", teksBuildConfig(firebaseProduksi["appId"]))
            buildConfigField("String", "FIREBASE_SENDER_ID", teksBuildConfig(firebaseProduksi["senderId"]))
            buildConfigField("String", "FIREBASE_PROJECT_ID", teksBuildConfig(firebaseProduksi["projectId"]))
        }
        create("staging") {
            dimension = "lingkungan"
            applicationIdSuffix = ".staging"
            versionNameSuffix = "-staging"
            buildConfigField(
                "String",
                "ALAMAT_SERVER",
                "\"https://absensi-staging.vinrul.my.id/api/v1/\""
            )
            buildConfigField(
                "String",
                "ALAMAT_DEBUG",
                "\"${alamatDebugProperti ?: "https://absensi-staging.vinrul.my.id/api/v1/"}\""
            )
            buildConfigField("String", "FIREBASE_API_KEY", teksBuildConfig(firebaseStaging["apiKey"]))
            buildConfigField("String", "FIREBASE_APP_ID", teksBuildConfig(firebaseStaging["appId"]))
            buildConfigField("String", "FIREBASE_SENDER_ID", teksBuildConfig(firebaseStaging["senderId"]))
            buildConfigField("String", "FIREBASE_PROJECT_ID", teksBuildConfig(firebaseStaging["projectId"]))
        }
    }

    signingConfigs {
        if (keystorePropertiesFile.exists()) {
            create("release") {
                storeFile = rootProject.file(keystoreProperties.getProperty("storeFile"))
                storePassword = keystoreProperties.getProperty("storePassword")
                keyAlias = keystoreProperties.getProperty("keyAlias")
                keyPassword = keystoreProperties.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        debug {
            isMinifyEnabled = false
            applicationIdSuffix = ".debug"
        }
        release {
            isMinifyEnabled = false
            if (keystorePropertiesFile.exists()) {
                signingConfig = signingConfigs.getByName("release")
            }
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.lifecycle.runtime.compose)

    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.material.icons.core)
    debugImplementation(libs.androidx.compose.ui.tooling)

    implementation(libs.kotlinx.coroutines.android)
    implementation(libs.kotlinx.serialization.json)

    implementation(libs.okhttp)

    implementation(libs.androidx.datastore.preferences)
    implementation(libs.androidx.work.runtime.ktx)
    implementation(libs.play.services.location)
    implementation(libs.osmdroid.android)
    implementation(libs.mediapipe.tasks.vision)
    implementation(libs.zxing.embedded)
    implementation(libs.androidx.camera.core)
    implementation(libs.androidx.camera.camera2)
    implementation(libs.androidx.camera.lifecycle)
    implementation(libs.androidx.camera.view)
    implementation(libs.play.app.update)
    implementation(libs.firebase.messaging)
}
