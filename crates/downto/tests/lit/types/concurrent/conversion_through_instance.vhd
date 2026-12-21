-- Formal parts with conversion functions named through a package
-- instance, in a procedure call and in the port map of a component seen
-- through a package instance: the instance names no formal, and the
-- formal is the operand (LRM 6.5.7.1, 8.3). GHDL 6.1.0 accepts it; NVC
-- 1.23.1 does not support a conversion in the formal part of a call.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package gpk is
  generic (n : integer);
  type rec is record
    v : bit_vector(1 downto 0);
    c : bit;
  end record;
  function conv (x : integer) return integer;
  function to_bit (b : boolean) return bit;
  procedure pr (o : out integer);
  component comp is
    port (o : out rec; q : out boolean);
  end component;
end package;
package body gpk is
  function conv (x : integer) return integer is
  begin
    return x;
  end function;
  function to_bit (b : boolean) return bit is
  begin
    if b then
      return '1';
    end if;
    return '0';
  end function;
  procedure pr (o : out integer) is
  begin
    o := n;
  end procedure;
end package body;
package pi is new work.gpk generic map (n => 1);
use work.pi;
entity e is
end;
architecture a of e is
  package li is new work.gpk generic map (n => 2);
  signal t0, t1, c, s : bit;
begin
  process
    variable v : integer;
  begin
    -- Conversion functions named through a package instance, a library
    -- unit and one declared here, applied to the formal o.
    pi.pr(pi.conv(o) => v);
    li.pr(li.conv(o) => v);
    wait;
  end process;
  -- A component seen through a package instance: members of the formal o
  -- and a conversion named through the instance applied to the formal q.
  u : li.comp port map (o.v(1) => t1, o.v(0) => t0, o.c => c, li.to_bit(q) => s);
end;
