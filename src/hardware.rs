//! № 10. В таблицах символ слева соответствует адресу 0.
fn add(a: usize, b: usize, mut carry: usize) -> usize {
    let mut out = 0;
    for i in 0..4 {
        let addr = 8 * ((a >> i) & 1) + 4 * ((b >> i) & 1) + 2 * carry;
        out |= usize::from(b"0011110011000011"[addr] - b'0') << i;
        carry = usize::from(b"0000001100111111"[addr] - b'0');
    }
    out | (carry << 4)
}
fn compare(a: usize, b: usize) -> (bool, bool) {
    let (ah, bh, al, bl) = (a >> 2, b >> 2, a & 3, b & 3);
    (ah == bh && al == bl, ah < bh || ah == bh && al < bl)
}
pub fn processor() {
    println!("1011 + 0110 = {:05b}", add(11, 6, 0));
    let (eq, lt) = compare(11, 6);
    println!("Равны: {eq}, первое меньше: {lt}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adder_and_comparator() {
        for a in 0..16 {
            for b in 0..16 {
                for c in 0..2 {
                    assert_eq!(add(a, b, c), a + b + c);
                }
                assert_eq!(compare(a, b), (a == b, a < b));
            }
        }
    }
}
