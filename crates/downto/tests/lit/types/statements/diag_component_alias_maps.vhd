-- The rules for an instance and for a configuration specification apply to
-- the component an alias denotes (LRM 6.6.1): the types of its generics and
-- ports, the ports that need an actual (6.5.7.3), and the place of a
-- specification for all instances of it, which is the last for that
-- component by any of its names (7.3.1).
-- component_alias_maps.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:234..238: error[DT0391]: a configuration specification for `all` instances of component cell comes before this one in the same declarative part, so it is not the last for that component (LRM 7.3.1)
-- CHECK-NEXT: t.vhd:283..286: error[DT0318]: '1' is not a literal of type integer
-- CHECK-NEXT: t.vhd:303..304: error[DT0302]: expression of type integer where type bit is required
-- CHECK-NEXT: t.vhd:324..326: error[DT0367]: port x of mode in has no actual, and it has no default (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:356..358: error[DT0351]: generic w has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture a of top is
  component cell is
    generic (w : integer);
    port (x : in bit);
  end component;
  alias ca is cell;
  signal i : integer;
  signal s : bit;
  for all : ca use open;
  for u1 : cell use open;
begin
  u1 : ca generic map (w => '1') port map (x => i);
  u2 : component ca generic map (w => 1);
  u3 : ca port map (x => s);
end architecture;
