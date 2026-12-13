// Streams already open, as a library is handed them: the bytes written, flushed or read are the effect, wherever the
// stream was opened; a stream or a writer in memory does nothing outside.
using System.IO;
using System.Net.Sockets;
using System.Text;

public static class StreamUtil
{
    public static void Append(FileStream fs, byte[] data)
    {
        fs.Write(data, 0, data.Length);
    }

    public static void FlushToDisk(FileStream fs)
    {
        fs.Flush(true);
    }

    public static int ReadHeader(FileStream fs, byte[] buffer)
    {
        return fs.Read(buffer, 0, 16);
    }

    public static long Size(string path)
    {
        var info = new FileInfo(path);
        return info.Exists ? info.Length : 0;
    }

    public static byte[] InMemory(byte[] data)
    {
        var ms = new MemoryStream();
        ms.Write(data, 0, data.Length);
        return ms.ToArray();
    }

    public static string Render(string name)
    {
        var w = new StringWriter();
        w.Write(name);
        return w.ToString();
    }

    public static int Send(Socket socket, byte[] data)
    {
        return socket.Send(data);
    }

    public static int Receive(NetworkStream stream, byte[] buffer)
    {
        return stream.Read(buffer, 0, buffer.Length);
    }
}
