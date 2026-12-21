package com.kidixdev.vnexusplay.xenon

import org.junit.Test

class ExpectedEngineTest {
    private val engine = "ab".repeat(32)

    @Test
    fun acceptsAMatchingOrMissingExpectation() {
        XenonClient.verifyExpectedEngine(null, engine)
        XenonClient.verifyExpectedEngine(engine, engine)
        XenonClient.verifyExpectedEngine(engine.uppercase(), engine)
    }

    @Test(expected = XenonException.EngineNotAuthenticated::class)
    fun refusesAnEngineThatDiffersFromTheQrCode() {
        XenonClient.verifyExpectedEngine("cd".repeat(32), engine)
    }
}
