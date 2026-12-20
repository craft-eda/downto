-- A local enumeration literal does not hide an imported literal of another
-- type: they are not homographs (LRM 4.5.2, 12.4 a), so both are visible.
-- RUN: downto bind --candidates --unit work.e e.vhd | FileCheck %s
-- CHECK: 156..158 t2 -> work.e(a).t2@type
-- CHECK-NEXT: 162..166 idle -> overloaded(2)
-- CHECK-NEXT: work.e(a).idle@literal
-- CHECK-NEXT: work.p.idle@literal
-- FILE: e.vhd
package p is
  type t1 is (idle, busy);
end package;
use work.p.all;
entity e is
end entity;
architecture a of e is
  type t2 is (idle, done);
  signal s : t2 := idle;
begin
end architecture;
