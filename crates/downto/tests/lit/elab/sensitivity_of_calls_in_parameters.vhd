-- A call elaborates the subtype and the default of each parameter of its
-- subprogram (LRM 14.6), so a call there makes the subprogram a parent (4.3):
-- the set of `all` has what it reads where the subprogram is called, and
-- nothing where it is only declared. The names of signals there are in no
-- statement and add nothing (11.3).
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK:   constrained: process
-- CHECK-NEXT:     sensitivity all: n
-- CHECK-NOT: ,
-- CHECK:   constrained_and_default: process
-- CHECK-NEXT:     sensitivity all: n, v
-- CHECK-NOT: ,
-- CHECK:   local: process
-- CHECK-NEXT:     sensitivity all: n
-- CHECK-NOT: ,
-- CHECK:   only_declared: process
-- CHECK-NEXT:     sensitivity all: m
-- CHECK-NOT: ,
-- CHECK:   declared_and_called: process
-- CHECK-NEXT:     sensitivity all: m, n
-- CHECK-NOT: ,
-- CHECK:   a_name: process
-- CHECK-NEXT:     sensitivity all:
-- CHECK-NOT: {{[a-z]}}
-- CHECK-NOT: ?
-- CHECK-NEXT:     variable z
-- CHECK-NOT: sensitivity
-- FILE: t.vhd
entity e is end entity;
architecture x of e is
  signal v : bit_vector(0 to 7);
  signal n, m : natural;
  impure function fn return natural is begin return n; end function;
  impure function fa return bit_vector is begin return v; end function;
  procedure ps (p : in bit_vector(0 to fn)) is begin null; end procedure;
  procedure pd (p : in bit_vector(0 to fn) := fa) is begin null; end procedure;
  procedure pl is variable k : bit_vector(0 to fn); begin null; end procedure;
  procedure pm (p : in bit_vector(0 to n)) is begin null; end procedure;
begin
  constrained : process (all) variable z : bit_vector(0 to 0); begin ps(z); end process;
  constrained_and_default : process (all) begin pd; end process;
  local : process (all) begin pl; end process;
  only_declared : process (all)
    procedure q (p : in bit_vector(0 to fn)) is begin null; end procedure;
    variable k : natural;
  begin k := m; end process;
  declared_and_called : process (all)
    procedure q (p : in bit_vector(0 to fn)) is begin null; end procedure;
    variable z : bit_vector(0 to 0);
    variable k : natural;
  begin q(z); k := m; end process;
  a_name : process (all) variable z : bit_vector(0 to 0); begin pm(z); end process;
end architecture;
