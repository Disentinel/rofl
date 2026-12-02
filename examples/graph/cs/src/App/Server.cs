using App.Util;
namespace App {
  public class Server : BaseServer, IRunner {
    private Checker checker = new Checker();
    public void Run() { this.Start(1); checker.Check("x"); Checker.Make(); Log(); }
    void Start(int n) { var h = new Helper(); h.Go(); }
  }
}
