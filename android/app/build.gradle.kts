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
        versionCode = 5
        versionName = "1.3.0"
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
}
