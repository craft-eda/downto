-- A formal part converts only a formal of mode out, inout, buffer or
-- linkage, and then the actual is not open; a formal associated
-- individually has no open association (LRM 6.5.7.1). NVC 1.23.1 rejects
-- the first two instances and accepts the third; GHDL 6.1.0 rejects the
-- first and third and stops with an internal error on the second.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:656..669: error[DT0368]: port i is of mode in: a formal part may convert only a formal of mode out, inout, buffer or linkage (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:726..739: error[DT0368]: the formal part of port o converts it, so its actual cannot be open (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:809..812: error[DT0368]: port r is associated individually, so none of its associations may be open (LRM 6.5.7.1)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type pair is record
    a, b : bit;
  end record;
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
  port (i : in bit; o : out bit; r : in pair := ('0', '0'));
end;
architecture a of sub is
begin
end;

use work.p.all;
entity e is
end;
architecture a of e is
  signal s, t : bit;
  signal b : boolean;
begin
  u2 : entity work.sub port map (to_boolean(i) => b, o => t);
  u3 : entity work.sub port map (i => s, to_boolean(o) => open);
  u4 : entity work.sub port map (i => s, o => t, r.a => s, r.b => open);
end;
