package com.kidixdev.vnexusplay.data

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import com.kidixdev.vnexusplay.xenon.ClientIdentity
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.cert.X509Certificate
import java.security.spec.ECGenParameterSpec
import javax.security.auth.x500.X500Principal

object DeviceIdentity {
    private const val KEYSTORE = "AndroidKeyStore"
    private const val ALIAS = "xenon-client"

    fun load(): ClientIdentity {
        val store = KeyStore.getInstance(KEYSTORE).apply { load(null) }
        if (!store.containsAlias(ALIAS)) generate()
        val entry = store.getEntry(ALIAS, null) as KeyStore.PrivateKeyEntry
        return ClientIdentity(entry.privateKey, entry.certificate as X509Certificate)
    }

    private fun generate() {
        val spec = KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_SIGN)
            .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
            .setDigests(
                KeyProperties.DIGEST_NONE,
                KeyProperties.DIGEST_SHA256,
                KeyProperties.DIGEST_SHA384,
                KeyProperties.DIGEST_SHA512,
            )
            .setCertificateSubject(X500Principal("CN=VNexus Play"))
            .build()
        KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, KEYSTORE).run {
            initialize(spec)
            generateKeyPair()
        }
    }
}
