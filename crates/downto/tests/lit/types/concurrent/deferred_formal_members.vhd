-- Formal parts for a component declared in a package instance: the name
-- at the root of a member is the formal, also below an index and when a
-- function of the same name is visible, and an expanded name rooted at a
-- library names a conversion function applied to the formal (LRM
-- 6.5.7.1). NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package cv is
  function to_bit (b : boolean) return bit;
end package;
package body cv is
  function to_bit (b : boolean) return bit is
  begin
    if b then
      return '1';
    end if;
    return '0';
  end function;
end package body;
package gp is
  generic (n : integer);
  type rec is record
    v : bit_vector(1 downto 0);
    c : bit;
  end record;
  component comp is
    port (o : out rec; q : out boolean);
  end component;
end package;
package pi is new work.gp generic map (n => 1);
use work.pi.all;
entity e is
end;
architecture a of e is
  signal t0, t1, c, s : bit;
  -- A function that shares the name of the formal o.
  function o (x : integer) return bit is
  begin
    return '1';
  end function;
begin
  -- Members of the formal o, whose port list typing does not see here,
  -- and a conversion named by an expanded name applied to the formal q.
  u : comp port map (o.v(1) => t1, o.v(0) => t0, o.c => c, work.cv.to_bit(q) => s);
end;
