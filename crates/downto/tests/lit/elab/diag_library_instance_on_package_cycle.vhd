-- The body of a waits, through the actual of the package instance i1, for the
-- full declaration of y in the body of b, which waits for the body of a: the
-- read in the actual is DT0468 (LRM 4.8, 14.2), as one in a itself would be.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT:   constant d : ?
-- CHECK-NEXT:   constant e : ?
-- CHECK-NEXT: t.vhd:317..325: warning[DT0468]: the deferred constant y is read before its full declaration, in the body of package b, is elaborated: the elaboration of that body waits, before it reaches the full declaration, for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2) (in package @work.a)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant k : natural;
end package;
package body g is
  constant k : natural := w * 10;
end package body;
package a is
  constant x : natural;
  constant s : natural := 1;
end package;
package b is
  constant y : natural;
end package;
package i1 is new work.g generic map (w => work.b.y);
package body a is
  constant x : natural := work.i1.k + 1;
end package body;
package body b is
  constant y : natural := work.a.x + 1;
end package body;
entity top is
end entity;
architecture t of top is
  constant c : natural := work.a.x;
  constant d : natural := work.b.y;
  constant e : natural := work.i1.k;
begin
end architecture;
