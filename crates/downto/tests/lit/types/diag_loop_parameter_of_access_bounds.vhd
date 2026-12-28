-- The bounds an access value gives are those of an array it designates (LRM 16.2.3), and
-- of one type with the other bound (LRM 5.3.2.2). loop_parameter_of_access_bounds.vhd is
-- the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:398..399: error[DT0302]: expression of type universal_integer where type color is required
-- CHECK: t.vhd:428..433: error[DT0330]: attribute 'low needs an array prefix, not access type int_ptr
-- CHECK-NEXT: t.vhd:437..443: error[DT0330]: attribute 'high needs an array prefix, not access type int_ptr
-- CHECK-NEXT: t.vhd:472..477: error[DT0330]: attribute 'low needs an array prefix, not access type rec_ptr
-- CHECK-NEXT: t.vhd:481..487: error[DT0330]: attribute 'high needs an array prefix, not access type rec_ptr
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type color is (red, green, blue);
  type hues is array (color range <>) of bit;
  type hues_ptr is access hues;
  type int_ptr is access integer;
  type rec is record a : bit; end record;
  type rec_ptr is access rec;
begin
  process
    variable h : hues_ptr;
    variable i : int_ptr;
    variable r : rec_ptr;
  begin
    for a in h'low to 3 loop end loop;
    for b in i'low to i'high loop end loop;
    for c in r'low to r'high loop end loop;
    wait;
  end process;
end architecture;
