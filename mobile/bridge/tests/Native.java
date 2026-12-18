package org.ebbstreet.game;

/** JVM check for the same non-static method signatures as the Kotlin object. */
public final class Native {
    static { System.loadLibrary("ebbstreet_mobile"); }
    native String command(String input);
    native byte[] rgba();
    public static void main(String[] args) {
        Native client = new Native();
        client.command("new");
        client.command("ferry");
        String outcome = client.command("advance 6000");
        if (!outcome.contains("\"hash\":\"76fa8d44ed996bd5\"")) throw new AssertionError(outcome);
        if (args.length > 0 && client.rgba().length != 960 * 600 * 4) throw new AssertionError();
        System.out.println(outcome);
    }
}
