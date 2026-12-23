-- The last element of a pathname names an object declared in the region
-- the elements before it name (LRM 8.7): a missing name, a name that is
-- not an object, and an object of another class than the external name's
-- are each reported once at the external name. A constant external name
-- denotes a constant or a generic constant, a signal one a signal or a
-- port, and a variable one a shared variable; the locals of a component
-- declaration are not reachable, the formals of the bound entity are.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic width : natural = 4
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:     constant c : integer = 1
-- CHECK-NEXT:   cu: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic width : natural = 4
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:     constant c : integer = 1
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     external signal .top.u.nothere : bit -> ?
-- CHECK-NEXT:     external signal .top.u.t : bit -> ?
-- CHECK-NEXT:     external constant .top.u.proc : integer -> ?
-- CHECK-NEXT:     external constant .top.u.s : bit -> ?
-- CHECK-NEXT:     external signal .top.u.c : integer -> ?
-- CHECK-NEXT:     external signal .top.u.v : counter -> ?
-- CHECK-NEXT:     external variable .top.u.s : bit -> ?
-- CHECK-NEXT:     external signal .top.u.width : natural -> ?
-- CHECK-NEXT:     external constant .top.u.width : natural -> :top:u:width
-- CHECK-NEXT:     external signal .top.u.d : bit -> :top:u:d
-- CHECK-NEXT:     external variable .top.u.v : counter -> :top:u:v
-- CHECK-NEXT:     external signal .top.cu.s : bit -> :top:cu:s
-- CHECK-NEXT:     external signal .top.cu.d : bit -> :top:cu:d
-- CHECK-NEXT: t.vhd:866..899: error[DT0461]: :top:u declares no object nothere (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:922..949: error[DT0462]: the external name is of class signal, but t at :top:u:t is not an object (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:977..1013: error[DT0462]: the external name is of class constant, but proc at :top:u:proc is not an object (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:1047..1076: error[DT0462]: the external name is of class constant, but s at :top:u:s is a signal (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:1110..1141: error[DT0462]: the external name is of class signal, but c at :top:u:c is a constant (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:1175..1206: error[DT0462]: the external name is of class signal, but v at :top:u:v is a shared variable (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:1240..1269: error[DT0462]: the external name is of class variable, but s at :top:u:s is a signal (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:1302..1337: error[DT0462]: the external name is of class signal, but width at :top:u:width is a constant (LRM 8.7) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package counters is
  type counter is protected
    procedure bump;
  end protected;
end package;
package body counters is
  type counter is protected body
    variable n : integer := 0;
    procedure bump is
    begin
      n := n + 1;
    end procedure;
  end protected body;
end package body;
use work.counters.all;
entity leaf is
  generic (width : natural := 4);
  port (d : in bit := '0');
end entity;
architecture a of leaf is
  signal s : bit;
  constant c : integer := 1;
  shared variable v : counter;
  type t is (x, y);
  procedure proc is
  begin
  end procedure;
begin
end architecture;
use work.counters.all;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (width : natural := 4);
    port (d : in bit := '0');
  end component;
begin
  u : entity work.leaf;
  cu : component leaf;
  b : block
    alias missing is << signal .top.u.nothere : bit >>;
    alias of_type is << signal .top.u.t : bit >>;
    alias of_procedure is << constant .top.u.proc : integer >>;
    alias signal_as_constant is << constant .top.u.s : bit >>;
    alias constant_as_signal is << signal .top.u.c : integer >>;
    alias variable_as_signal is << signal .top.u.v : counter >>;
    alias signal_as_variable is << variable .top.u.s : bit >>;
    alias generic_as_signal is << signal .top.u.width : natural >>;
    alias ok_generic is << constant .top.u.width : natural >>;
    alias ok_port is << signal .top.u.d : bit >>;
    alias ok_shared is << variable .top.u.v : counter >>;
    alias ok_component is << signal .top.cu.s : bit >>;
    alias ok_formal is << signal .top.cu.d : bit >>;
  begin
  end block;
end architecture;
