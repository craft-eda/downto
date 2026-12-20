-- Type marks are compared by what they denote, not by spelling: t and
-- work.p.t are the same type, so the second specification is a homograph in
-- the same region (LRM 4.5.1, 12.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:150..151: error[DT0208]: f is already declared in this declarative region
-- CHECK-NEXT: e.vhd:127..128: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  type t is range 0 to 3;
end package;
use work.p.all;
entity e is
end entity;
architecture a of e is
  procedure f (x : t);
  procedure f (x : work.p.t);
  procedure f (x : t) is
  begin
  end procedure;
begin
end architecture;
