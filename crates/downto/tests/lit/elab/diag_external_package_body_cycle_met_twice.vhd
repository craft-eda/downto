-- The body of package p reads the deferred constants b and e of package q
-- in one declaration; the body of q gives e the value of p.x before it
-- gives b the external value of p plus one. The body of q meets the same
-- cycle twice while waiting for x: the body of p gives up its read of b,
-- which is reported (DT0468, LRM 4.8, 14.2), then its read of e, which
-- its evaluation no longer reaches. x has no value, and b has its value,
-- 5, with no internal error.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : integer = 5
-- CHECK-NEXT: t.vhd:366..374: warning[DT0468]: the deferred constant b is read before its full declaration, in the body of package q, is elaborated: the elaboration of that body waits, before it reaches the full declaration, for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2) (in package @work.p)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package p is
  constant pa : integer := << constant .top.u.c : integer >>;
  constant x : integer;
end package;
package q is
  constant e : integer;
  constant b : integer;
end package;
package body p is
  constant x : integer := work.q.b + work.q.e;
end package body;
package body q is
  constant e : integer := work.p.x + 1;
  constant b : integer := work.p.pa + 1;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p.x;
  constant r2 : integer := work.q.b;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
