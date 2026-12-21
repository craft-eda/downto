-- A conversion in the actual part must give the type of the formal (LRM
-- 6.5.7.1). NVC 1.23.1 and GHDL 6.1.0 reject it.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:586..599: error[DT0302]: expression of type boolean where type bit is required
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
  u2 : entity work.sub port map (to_boolean(io) => to_boolean(s));
end;
