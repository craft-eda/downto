-- Two package instances whose bodies read deferred constants of each other
-- (LRM 4.8, 14.2). Those that wait for nothing on the cycle have values, as
-- hi.j = gi.l + 1 = 5. The full declaration of gi.k needs hi.i, which needs
-- gi.k: no order of elaboration gives it a value, so the read is the warning
-- DT0470 and what depends on it is unknown.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   signal s1 : bit_vector(0 to 5)
-- CHECK-NEXT:   signal s2 : ?
-- CHECK-NEXT: t.vhd:225..231: warning[DT0470]: the deferred constant i is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8) (in package @work.gi)
-- CHECK-NEXT: t.vhd:345..354: note: reported here
-- CHECK-NEXT: t.vhd:272..278: warning[DT0470]: the deferred constant k is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8) (in package @work.hi)
-- CHECK-NEXT: t.vhd:463..472: note: reported here
-- CHECK-NEXT: t.vhd:619..628: warning[DT0470]: the deferred constant k is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant l : natural := w + 1;
  constant k : natural;
end package;
package h is
  generic (w : natural);
  constant j : natural;
  constant i : natural;
end package;
package gi is new work.g generic map (w => 3);
package hi is new work.h generic map (w => 3);
package body g is
  constant k : natural := work.hi.i + 1;
end package body;
package body h is
  constant j : natural := work.gi.l + 1;
  constant i : natural := work.gi.k + 1;
end package body;
entity top is
end entity;
architecture a of top is
  signal s1 : bit_vector(0 to work.hi.j);
  signal s2 : bit_vector(0 to work.gi.k);
begin
end architecture;
