// Runs one case of src/ with every outside input marked, and prints `hit KIND MARK` for each sink that saw a marker and
// that only this process can see: SQL (a DbProviderFactory of its own), a request (an HttpListener of its own), a type
// name (the TypeLoadException), a document deserialized (Doc.Seen). A command and a path are seen by trace.py from the
// system calls. Driven by trace.py, which says how to build it.
using System;
using System.Data;
using System.Data.Common;
using System.IO;
using System.Net;
using System.Reflection;
using System.Text;
using System.Threading;

public static class Run
{
    static readonly string[] Marks = { "zqenvq", "zqstdinq", "zqargvq", "zqfileq", "zqnetq" };

    public static void Hit(string kind, object said)
    {
        if (said == null) return;
        foreach (string m in Marks) if (said.ToString().Contains(m)) Console.WriteLine("hit " + kind + " " + m);
    }

    public static void Main(string[] a)
    {
        File.WriteAllText("in.txt", "zqfileq\n");
        File.WriteAllText("doc.xml", "<Doc xmlns=\"http://schemas.datacontract.org/2004/07/App\"><Name>zqfileq</Name></Doc>");
        App.Doc.Seen = name => Hit("deserialize", name);
        DbProviderFactories.RegisterFactory("Trace", TraceFactory.Instance);
        var server = new HttpListener();
        server.Prefixes.Add("http://127.0.0.1:18431/");
        server.Start();
        new Thread(() =>
        {
            while (server.IsListening)
            {
                HttpListenerContext x;
                try { x = server.GetContext(); } catch { return; }
                Hit("request", x.Request.Url);
                byte[] body = Encoding.UTF8.GetBytes("zqnetq");
                x.Response.OutputStream.Write(body, 0, body.Length);
                x.Response.Close();
            }
        }) { IsBackground = true }.Start();
        try
        {
            Type c = typeof(App.Cases).Assembly.GetType("App." + a[0]);
            if (a[1] == "Main") c.GetMethod("Main").Invoke(null, new object[] { new[] { "zqargvq" } });
            else c.GetMethod(a[1]).Invoke(null, null);
        }
        catch (TargetInvocationException e)
        {
            if (e.InnerException is TypeLoadException t) Hit("code", t.Message);
            else Console.WriteLine("threw " + e.InnerException);
        }
        finally
        {
            server.Stop();
        }
    }

    sealed class TraceFactory : DbProviderFactory
    {
        public static readonly TraceFactory Instance = new TraceFactory();
        public override DbConnection CreateConnection() => new TraceConnection();
    }

    sealed class TraceConnection : DbConnection
    {
        public override string ConnectionString { get; set; } = "";
        public override string Database => "trace";
        public override string DataSource => "trace";
        public override string ServerVersion => "1";
        public override ConnectionState State => ConnectionState.Open;
        public override void ChangeDatabase(string databaseName) { }
        public override void Close() { }
        public override void Open() { }
        protected override DbTransaction BeginDbTransaction(IsolationLevel isolationLevel) => throw new NotSupportedException();
        protected override DbCommand CreateDbCommand() => new TraceCommand();
    }

    sealed class TraceCommand : DbCommand
    {
        readonly TraceParameters parameters = new TraceParameters();
        public override string CommandText { get; set; } = "";
        public override int CommandTimeout { get; set; }
        public override CommandType CommandType { get; set; }
        public override bool DesignTimeVisible { get; set; }
        public override UpdateRowSource UpdatedRowSource { get; set; }
        protected override DbConnection DbConnection { get; set; }
        protected override DbParameterCollection DbParameterCollection => parameters;
        protected override DbTransaction DbTransaction { get; set; }
        public override void Cancel() { }
        public override int ExecuteNonQuery() { Hit("sql", CommandText); return 0; }
        public override object ExecuteScalar() { Hit("sql", CommandText); return null; }
        public override void Prepare() { }
        protected override DbParameter CreateDbParameter() => new TraceParameter();
        protected override DbDataReader ExecuteDbDataReader(CommandBehavior behavior)
        {
            Hit("sql", CommandText);
            return new DataTable().CreateDataReader();
        }
    }

    sealed class TraceParameter : DbParameter
    {
        public override DbType DbType { get; set; }
        public override ParameterDirection Direction { get; set; }
        public override bool IsNullable { get; set; }
        public override string ParameterName { get; set; } = "";
        public override int Size { get; set; }
        public override string SourceColumn { get; set; } = "";
        public override bool SourceColumnNullMapping { get; set; }
        public override object Value { get; set; }
        public override void ResetDbType() { }
    }

    sealed class TraceParameters : DbParameterCollection
    {
        readonly System.Collections.Generic.List<DbParameter> items = new();
        public override int Count => items.Count;
        public override object SyncRoot => items;
        public override int Add(object value) { items.Add((DbParameter)value); return items.Count - 1; }
        public override void AddRange(Array values) { foreach (object v in values) Add(v); }
        public override void Clear() => items.Clear();
        public override bool Contains(object value) => items.Contains((DbParameter)value);
        public override bool Contains(string value) => IndexOf(value) >= 0;
        public override void CopyTo(Array array, int index) => ((System.Collections.ICollection)items).CopyTo(array, index);
        public override System.Collections.IEnumerator GetEnumerator() => items.GetEnumerator();
        public override int IndexOf(object value) => items.IndexOf((DbParameter)value);
        public override int IndexOf(string parameterName) => items.FindIndex(p => p.ParameterName == parameterName);
        public override void Insert(int index, object value) => items.Insert(index, (DbParameter)value);
        public override void Remove(object value) => items.Remove((DbParameter)value);
        public override void RemoveAt(int index) => items.RemoveAt(index);
        public override void RemoveAt(string parameterName) => items.RemoveAt(IndexOf(parameterName));
        protected override DbParameter GetParameter(int index) => items[index];
        protected override DbParameter GetParameter(string parameterName) => items[IndexOf(parameterName)];
        protected override void SetParameter(int index, DbParameter value) => items[index] = value;
        protected override void SetParameter(string parameterName, DbParameter value) => items[IndexOf(parameterName)] = value;
    }
}
