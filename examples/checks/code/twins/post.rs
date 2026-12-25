// Two copies of a request that differ by a check, and one that has it.
fn post(url: &str, body: Option<&str>, limit: usize) -> Result<Answer, String> {
    let request = Request::new(url).header("accept", "text/plain").timeout(Duration::from_secs(30));
    if body.is_some_and(|b| b.len() > limit) { // !guard_missing
        return Err("the body is too long".into());
    }
    let answer = request.send(body).map_err(|e| format!("the request to {url} was not sent: {e}"))?;
    Ok(answer)
}

fn put(url: &str, body: Option<&str>) -> Result<Answer, String> {
    log(url);
    let request = Request::new(url).header("accept", "text/plain").timeout(Duration::from_secs(30));
    let answer = request.send(body).map_err(|e| format!("the request to {url} was not sent: {e}"))?;
    Ok(answer)
}

fn first(rows: &mut Rows, new: bool, seen: bool) {
    if new && !seen { // !condition_shorter
        rows.count += 1;
        rows.last = rows.first.take();
    }
}

fn second(rows: &mut Rows, new: bool) {
    if new {
        rows.count += 1;
        rows.last = rows.first.take();
    }
}

fn total(xs: &[Item]) -> usize {
    let mut sum = 0; // !same_code
    for x in xs {
        sum += x.price * x.count + if x.heavy { x.weight * 3 } else { 0 };
    }
    let sum = if sum > 1000 { sum - sum / 10 } else { sum };
    let tax = sum * 20 / 100;
    let tax = if tax > 100 { tax - tax / 50 } else { tax };
    sum + tax
}

fn owed(xs: &[Item], paid: usize) -> usize {
    log("owed");
    let mut sum = 0;
    for x in xs {
        sum += x.price * x.count + if x.heavy { x.weight * 3 } else { 0 };
    }
    let sum = if sum > 1000 { sum - sum / 10 } else { sum };
    let tax = sum * 20 / 100;
    let tax = if tax > 100 { tax - tax / 50 } else { tax };
    sum + tax - paid
}
