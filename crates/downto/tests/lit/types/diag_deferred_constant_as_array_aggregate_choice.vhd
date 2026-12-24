-- A simple name as a choice of an array aggregate denotes an index value,
-- so naming a deferred constant there before its full declaration is an
-- error (LRM 4.8), as an expanded name is; a choice of a record aggregate
-- names an element, not the constant. NVC 1.23.1 rejects the design;
-- GHDL 6.1.0 accepts it.
-- RUN: not downto types p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:145..146: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK: p.vhd:181..182: error[DT0222]: deferred constant b is named before the end of its full declaration, other than in a default of a component generic or port or of a subprogram parameter (LRM 4.8)
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  constant b : integer;
  type arr is array (1 to 1) of bit;
  type rec is record
    b : bit;
  end record;
  constant v : arr := (b => '1');
  constant w : arr := (p.b => '1');
  constant r : rec := (b => '1');
end package;
package body p is
  constant b : integer := 1;
end package body;
