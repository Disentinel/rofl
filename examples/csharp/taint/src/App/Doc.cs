using System;
using System.Runtime.Serialization;

namespace App
{
    [DataContract]
    public class Doc
    {
        public static Action<string> Seen;

        [DataMember]
        public string Name;

        [OnDeserialized]
        void Done(StreamingContext c)
        {
            Seen?.Invoke(Name);
        }
    }
}
