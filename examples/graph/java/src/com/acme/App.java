package com.acme;

import com.acme.util.Checker;
import java.util.List;

public class App extends Base implements Runnable {
    private Checker checker = new Checker();

    public void run() {
        this.start(1);
        checker.check("x");
        Checker.make().check("y");
        Helper.go();
    }

    void start(int n) { helpMe(n); }
}
