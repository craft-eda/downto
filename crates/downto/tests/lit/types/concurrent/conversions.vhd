-- A conversion in the formal part gives the type of the actual designator,
-- and one in the actual part the type of the formal (LRM 6.5.7.1). NVC
-- 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.sub(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  function to_bit (x : boolean) return bit;
  function to_boolean (x : bit) return boolean;
end package;
package body p is
  function to_bit (x : boolean) return bit is
  begin
    return '0';
  end function;
  function to_boolean (x : bit) return boolean is
  begin
    return false;
  end function;
end package body;

use work.p.all;
entity sub is
  port (io : inout bit);
end;
architecture a of sub is
begin
end;

use work.p.all;
entity e is
end;
architecture a of e is
  signal flag : boolean;
  signal s : bit;
begin
  u1 : entity work.sub port map (to_boolean(io) => to_bit(flag));
end;
