-- A package instance and a package of one name are an error (LRM 12.3). The
-- design tells what their bodies declare apart, as what they declare. The
-- body of a package that is not declared has a number of its own.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: t = work.top(rtl).p(body).t range 0 to 3
-- CHECK-NEXT: type 2: t = work.top(rtl).p#2(body).t range 0 to 3
-- CHECK-NEXT: type 3: t = work.top(rtl).q(body).t range 0 to 3
-- CHECK-NEXT: type 4: t = work.top(rtl).q#2(body).t range 0 to 3
-- CHECK-NEXT: constant w of work.top(rtl).p : type 0 = 1 at
-- CHECK-NEXT: constant k of work.top(rtl).p(body) : type 1 = 1 at
-- CHECK-NEXT: constant c of work.top(rtl).p#2 : type 0 = 3 at
-- CHECK-NEXT: constant k of work.top(rtl).p#2(body) : type 2 = 2 at
-- CHECK-NEXT: constant w of work.top(rtl).q : type 0 = 2 at
-- CHECK-NEXT: constant k of work.top(rtl).q(body) : type 3 = 1 at
-- CHECK-NEXT: constant k of work.top(rtl).q#2(body) : type 4 = 3 at
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0208]: p is already declared in this declarative region
-- FILE: t.vhd
package g is
  generic (w : natural);
end package;
package body g is
  type t is range 0 to 3;
  constant k : t := 1;
end package body;
entity top is
end entity;
architecture rtl of top is
  package p is new work.g generic map (w => 1);
  package p is
    constant c : natural := 3;
  end package;
  package body p is
    type t is range 0 to 3;
    constant k : t := 2;
  end package body;
  package q is new work.g generic map (w => 2);
  package body q is
    type t is range 0 to 3;
    constant k : t := 3;
  end package body;
begin
end architecture;
