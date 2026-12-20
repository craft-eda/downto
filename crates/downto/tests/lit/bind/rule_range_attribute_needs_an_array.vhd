-- The prefix of 'RANGE and 'REVERSE_RANGE must be appropriate for an array
-- (LRM 16.2.3): a scalar type, or a subtype of one, is an error. GHDL agrees;
-- NVC 1.23.1 accepts these. Objects of scalar types are left to typing.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:221..226: error[DT0218]: the prefix of 'range must be an array, not scalar type t
-- CHECK-NEXT: e.vhd:257..270: error[DT0218]: the prefix of 'reverse_range must be an array, not scalar type e
-- CHECK-NEXT: e.vhd:301..306: error[DT0218]: the prefix of 'range must be an array, not scalar subtype s
-- CHECK-NOT: error
-- FILE: e.vhd
entity rg is
end entity;
architecture a of rg is
  type t is range 0 to 3;
  type e is (x, y);
  subtype s is integer range 0 to 3;
  type arr is array (t) of bit;
  signal v : arr;
begin
  process
  begin
    for i in t'range loop end loop;
    for i in e'reverse_range loop end loop;
    for i in s'range loop end loop;
    for i in arr'range loop end loop;
    for i in v'range loop end loop;
    wait;
  end process;
end architecture;
