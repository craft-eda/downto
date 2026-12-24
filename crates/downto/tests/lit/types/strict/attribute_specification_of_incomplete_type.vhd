-- By default an attribute specification may decorate an incomplete type
-- before its full declaration, as NVC 1.23.1 and GHDL 6.1.0 accept; under
-- --strict it is DT0910 (LRM 5.4.2, 7.2).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type node;
  attribute size : integer;
  attribute size of node : type is 8;
  type hook is access node;
  type node is record
    count : integer;
    rest : hook;
  end record;
end;
