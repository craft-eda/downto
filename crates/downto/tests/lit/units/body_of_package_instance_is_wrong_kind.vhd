-- Only an uninstantiated package declaration takes a body.
-- RUN: not downto units a.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0204]: work.i is a package instance, expected an uninstantiated package
-- FILE: a.vhd
package g is
  generic (n : natural);
end;
package i is new work.g generic map (n => 1);
package body i is
end;
