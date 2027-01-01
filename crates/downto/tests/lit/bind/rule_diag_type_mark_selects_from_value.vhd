-- A name that selects from an object or a call denotes an element (LRM 8.3),
-- so it is no type mark (LRM 6.3). It is reported once, and not where the
-- alias it selects from is itself in error. The attribute 'SUBTYPE of an
-- element is a type mark (LRM 16.2).
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: p.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0218]: x is selected from constant k, so the name denotes no type or subtype (LRM 8.3)
-- CHECK-NEXT: p.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0218]: y is selected from a value, so the name denotes no type or subtype (LRM 8.3)
-- CHECK-NEXT: p.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0218]: x is selected from function g, so the name denotes no type or subtype (LRM 8.3)
-- CHECK-NEXT: p.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0206]: nothing is not declared
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  type r is record
    x : bit;
  end record;
  function g return r;
  constant k : r := (x => '0');
  signal s : k.x;
  signal t : k.x.y;
  signal u : g.x;
  signal v : k.x'subtype;
  alias bad is nothing.at_all;
  signal w : bad.z;
end package;
