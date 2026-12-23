-- An external signal name, or an alias of one, is a signal like any other
-- for the processes that name it (LRM 8.7, 6.6.2): it is in the
-- sensitivity set of the process, printed as the path of its object, and
-- a target of an assignment gives the process a driver of the part of
-- that signal it names (LRM 14.7.2), as does an alias of a part of it.
-- Each such driver is a source of the signal in the instance that
-- declares it, with that instance's own sources (LRM 6.4.2.3). Here every
-- signal has one source, and a resolved one two.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external signal .top.d.lanes : bit_vector(7 downto 0) -> :top:d:lanes
-- CHECK-NEXT:   external signal .top.d.lanes : bit_vector(7 downto 0) -> :top:d:lanes
-- CHECK-NEXT:   external signal .top.d.ready : bit -> :top:d:ready
-- CHECK-NEXT:   external signal .top.d.shared_line : rbit -> :top:d:shared_line
-- CHECK-NEXT:   external signal .top.d.ready : bit -> :top:d:ready
-- CHECK-NEXT:   external signal .top.d.idle : bit -> :top:d:idle
-- CHECK-NEXT:   external signal .top.d.ready : bit -> :top:d:ready
-- CHECK-NEXT:   d: work.dut(rtl)
-- CHECK-NEXT:     signal ready : bit
-- CHECK-NEXT:     signal lanes : bit_vector(7 downto 0)
-- CHECK-NEXT:     signal shared_line : rbit
-- CHECK-NEXT:     signal idle : bit
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives lanes(7 downto 4)
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       drives shared_line
-- CHECK-NEXT:   stim: process
-- CHECK-NEXT:     drives :top:d:lanes(2)
-- CHECK-NEXT:     drives :top:d:lanes(0)
-- CHECK-NEXT:     drives :top:d:ready
-- CHECK-NEXT:     drives :top:d:shared_line
-- CHECK-NEXT:   watch: process
-- CHECK-NEXT:     sensitivity :top:d:ready, lo
-- CHECK-NEXT:   follow: assignment
-- CHECK-NEXT:     sensitivity :top:d:ready
-- CHECK-NEXT:     drives :top:d:idle
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package res is
  function any_one (v : bit_vector) return bit;
  subtype rbit is any_one bit;
end package;
package body res is
  function any_one (v : bit_vector) return bit is
  begin
    for i in v'range loop
      if v(i) = '1' then
        return '1';
      end if;
    end loop;
    return '0';
  end function;
end package body;

use work.res.all;
entity dut is
end entity;
architecture rtl of dut is
  signal ready : bit;
  signal lanes : bit_vector(7 downto 0);
  signal shared_line : rbit;
  signal idle : bit;
begin
  lanes(7 downto 4) <= "0000";
  shared_line <= '0';
end architecture;

use work.res.all;
entity top is
end entity;
architecture rtl of top is
  alias lo is << signal .top.d.lanes : bit_vector(7 downto 0) >>;
  alias lo_half is << signal .top.d.lanes : bit_vector(7 downto 0) >>(3 downto 0);
begin
  d : entity work.dut;
  stim : process is
  begin
    << signal .top.d.ready : bit >> <= '1';
    lo(2) <= '1';
    lo_half(0) <= '1';
    << signal .top.d.shared_line : rbit >> <= '1';
    wait;
  end process;
  watch : process (<< signal .top.d.ready : bit >>, lo) is
  begin
  end process;
  follow : << signal .top.d.idle : bit >> <= not << signal .top.d.ready : bit >>;
end architecture;
