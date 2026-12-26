-- A choice in the default of a port of a nested block names a port of the block
-- around it, which is of another list, so DT0225 does not apply (LRM 6.5.6.1).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:255..265: warning[DT0902]: the default expression of an interface object is not static, as s is a port: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  type t is array (integer range <>) of bit;
  signal i : integer;
  signal v : t(0 to 0);
begin
  outer : block
    port (s : in integer);
    port map (i);
  begin
    inner : block
      port (d : in t := (s => '1'));
      port map (v);
    begin
    end block;
  end block;
end architecture;
