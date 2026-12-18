buildscript {
    configurations.classpath {
        resolutionStrategy.activateDependencyLocking()
    }
    dependencies {
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.5.0")
    }
}

plugins {
    id("com.android.application") version "9.5.3"
}

android {
    namespace = "org.ebbstreet.game"
    compileSdk {
        version = release(37) {
            minorApiLevel = 2
        }
    }
    buildToolsVersion = "37.0.0"
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "org.ebbstreet.game"
        minSdk = 29
        targetSdk = 37
        versionCode = 1
        versionName = "0.1.0"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

configurations.matching { it.name in setOf("debugRuntimeClasspath", "debugUnitTestRuntimeClasspath") }.configureEach {
    resolutionStrategy.activateDependencyLocking()
}

dependencies {
    testImplementation("org.jetbrains.kotlin:kotlin-test-junit:2.5.0")
}

tasks.named("preBuild") {
    doFirst {
        for (abi in listOf("arm64-v8a", "x86_64")) {
            check(file("src/main/jniLibs/$abi/libebbstreet_mobile.so").isFile) {
                "Missing JNI library for $abi. Run ./build-native.sh first."
            }
        }
    }
}
