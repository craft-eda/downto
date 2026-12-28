-- 'ELEMENT of an access value is that of the array it designates (LRM 8.1, 16.2.3): not
-- through two access types, not of an object that is no array, and not of the access type
-- itself, which denotes no array subtype. element_of_access_values.vhd is the twin.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:351..361: error[DT0330]: the prefix of 'element must be an array, not access type words_ptr
-- CHECK-NEXT: t.vhd:385..394: error[DT0330]: the prefix of 'element must be an array, not integer type integer
-- CHECK-NEXT: t.vhd:419..436: error[DT0330]: the prefix of 'element must be an array, not access type words_ptr
-- CHECK-NEXT: t.vhd:483..487: error[DT0302]: expression of type boolean where type bit_vector is required
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
  process
    type words is array (natural range <>) of bit_vector(1 downto 0);
    type words_ptr is access words;
    type ptr_ptr is access words_ptr;
    type int_ptr is access integer;
    variable v : words_ptr;
    variable vv : ptr_ptr;
    variable i : int_ptr;
    variable twice : vv'element;
    variable scalar : i'element;
    variable of_type : words_ptr'element;
    variable x : v'element;
  begin
    x := true;
    wait;
  end process;
end architecture;
