package demo;

import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.net.HttpURLConnection;
import java.net.Socket;
import java.net.URL;

public class Obj {
    static int readIt(java.io.File f) throws Exception {
        FileInputStream in = new FileInputStream(f);
        return in.read();
    }

    static void writeIt(java.io.File f) throws Exception {
        FileOutputStream out = new FileOutputStream(f);
        out.write(1);
    }

    static Object http(URL url) throws Exception {
        HttpURLConnection c = (HttpURLConnection) url.openConnection();
        return c.getInputStream();
    }

    static Object sock() throws Exception {
        Socket s = new Socket("h", 1);
        return s.getInputStream();
    }
}
