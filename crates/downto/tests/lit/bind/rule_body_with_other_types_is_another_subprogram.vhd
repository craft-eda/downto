-- A subprogram body completes the specification it conforms to (LRM 4.10). One
-- with other parameter types is a subprogram of its own, also where its
-- parameter names are those of a specification (LRM 4.2, 4.5.1), so a call and a
-- signature see it beside the others (LRM 4.5.3). A type mark that ends in the
-- same name can be of another type, also of one declared between the two.
-- RUN: downto bind --candidates p.vhd | FileCheck %s
-- CHECK: work.e(a) architecture p.vhd
-- CHECK: p -> overloaded(3)
-- CHECK-NEXT: work.e(a).p[1]@procedure
-- CHECK-NEXT: work.e(a).p[2]@procedure
-- CHECK-NEXT: work.e(a).p[3]@procedure
-- CHECK: q -> overloaded(2)
-- CHECK-NEXT: work.e(a).q[1]@procedure
-- CHECK-NEXT: work.e(a).q[2]@procedure
-- CHECK: r -> overloaded(2)
-- CHECK-NEXT: work.e(a).r[1]@procedure
-- CHECK-NEXT: work.e(a).r[2]@procedure
-- CHECK: s -> work.e(a).s@procedure
-- CHECK-NOT: error
-- FILE: p.vhd
package p1 is
  type t is (one, two);
end package;
package p2 is
  type t is (three, four);
end package;
use work.p1.t;
entity e is
end entity;
architecture a of e is
  procedure p (x : in bit);
  procedure p (x : in integer);
  procedure p (x : in real) is begin end procedure;
  procedure p (x : in bit) is begin end procedure;
  procedure p (x : in integer) is begin end procedure;
  procedure q (x : in work.p1.t);
  procedure q (x : in work.p2.t) is begin end procedure;
  procedure q (x : in work.p1.t) is begin end procedure;
  procedure s (x : in t);
  procedure s (x : in work.p1.t) is begin end procedure;
  procedure r (x : in t);
  type t is (five, six);
  procedure r (x : in t) is begin end procedure;
  procedure r (x : in work.p1.t) is begin end procedure;
begin
  process
  begin
    p(1.0);
    q(work.p2.three);
    r(five);
    s(work.p1.one);
    wait;
  end process;
end architecture;
