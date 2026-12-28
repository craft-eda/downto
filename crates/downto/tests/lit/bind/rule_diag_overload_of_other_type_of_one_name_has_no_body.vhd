-- A body completes the specification whose types it has (LRM 4.10), not one whose
-- type marks end in the same names and denote other types: that one has no body
-- (LRM 4.2, 4.3).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0220]: procedure p has no body
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0220]: function f has no body
-- CHECK-NOT: error
-- FILE: t.vhd
package h is
  generic (n : integer);
  type t is (x, y);
end package;
package i is new work.h generic map (1);
package j is new work.h generic map (1);
entity top is
end entity;
architecture a of top is
  procedure p (v : in work.i.t);
  procedure p (v : in work.j.t);
  procedure p (v : in work.i.t) is begin end procedure;
  function f (v : work.i.t) return integer;
  function f (v : work.j.t) return integer is begin return 1; end function;
begin
end architecture;
