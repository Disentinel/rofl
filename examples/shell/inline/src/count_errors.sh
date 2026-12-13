sed -n '/ERROR/p' app.log | sort | uniq -c
