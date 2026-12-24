-- By default, a deferred constant named as a choice of an array aggregate in
-- the default of a formal generic, before its full declaration, is accepted,
-- as any name of it there is; under --strict it is DT0915 (LRM 4.8).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant b : integer;
  type arr is array (1 to 1) of bit;
  package n is
    generic (g : arr := (b => '1'));
  end package n;
end package;
package body p is
  constant b : integer := 1;
end package body;
