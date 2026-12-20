-- A non-overloadable declaration is a homograph of every predefined operation
-- of its designator (LRM 12.3). The MAXIMUM of ints, declared in the process,
-- hides the architecture's constant there, so the call names the predefined
-- operation alone. NVC 1.23.1 and GHDL 6.1.0 both analyse this design; GHDL
-- warns that ints hides the constant.
-- RUN: downto bind --candidates e.vhd | FileCheck %s
-- CHECK: 217..221 ints -> work.e(a).process#1.ints@type
-- CHECK-NEXT: 233..240 maximum -> work.e(a).process#1.maximum(ints)@implicit
-- CHECK-NEXT: 241..242 v -> work.e(a).process#1.v@variable
-- CHECK-NOT: overloaded
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  constant maximum : integer := 7;
begin
  process
    type ints is array (natural range <>) of integer;
    variable v : ints(0 to 1) := (others => 0);
    variable w : ints(0 to 1) := maximum(v, v);
  begin
    wait;
  end process;
end architecture;
