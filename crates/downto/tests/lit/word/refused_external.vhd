-- What an external name can denote and the stages do not have: the object of an
-- alias, a signal of a package that a block declares, a view with more elements
-- than the object has, a variable, and nothing at all. Each is unknown with its
-- reason and refused (DS-12, WS-12, LRM 8.7, 9.2.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: signal s of work.leaf(rtl).pk : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal v : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: shared variable count : type 3 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: sources of s: unknown; unresolved
-- CHECK-NEXT: sources of v: unknown; unresolved
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: a name of the sensitivity list: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a name of the sensitivity list is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: unknown 2: a name of the sensitivity list: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a name of the sensitivity list is an external name of an object of a package in a block, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 3: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name of an object of a package in a block, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 4: a name of the sensitivity list: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a name of the sensitivity list is an external name with more elements than its object has, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 5: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name with more elements than its object has, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 6: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 7: a part of what the call does: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a part of what the call does is an external name of a variable, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 8: subprogram add: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: subprogram add is a method of a protected type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: port o : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process by_alias in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the value assigned
-- CHECK-NEXT: without item: o(0)
-- CHECK-NEXT: process packaged in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the value assigned
-- CHECK-NEXT: without item: o(1)
-- CHECK-NEXT: process longer in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the value assigned
-- CHECK-NEXT: without item: o(2)
-- CHECK-NEXT: process missing in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the value assigned
-- CHECK-NEXT: without item: o(3)
-- CHECK-NEXT: process variables in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know subprogram add
-- CHECK-NEXT: sources of o: process 0, process 1, process 2, process 3, unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a name of the sensitivity list is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process by_alias has no items: the design does not know the value assigned (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the value assigned is an external name of an alias, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a name of the sensitivity list is an external name of an object of a package in a block, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name of an object of a package in a block, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process packaged has no items: the design does not know the value assigned (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the value assigned is an external name of an object of a package in a block, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0466]: the external name views :top:u:v with 3 elements where the object has 2: the elements beyond those of the object match none (LRM 8.7, 9.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a name of the sensitivity list is an external name with more elements than its object has, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name with more elements than its object has, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process longer has no items: the design does not know the value assigned (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the value assigned is an external name with more elements than its object has, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0467]: :top:u declares no object none (LRM 8.7); the name is evaluated only during simulation (in instance :top)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process missing has no items: the design does not know the value assigned (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of what the call does is an external name of a variable, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram add is a method of a protected type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: process variables has no items: the design does not know subprogram add (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: subprogram add is a method of a protected type, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
package counting is
  type counter is protected
    procedure add (n : in integer);
  end protected;
end package;
package body counting is
  type counter is protected body
    variable total : integer := 0;
    procedure add (n : in integer) is
    begin
      total := total + n;
    end procedure;
  end protected body;
end package body;
entity leaf is
end entity;
architecture rtl of leaf is
  package pk is
    signal s : bit;
  end package;
  signal v : bit_vector(0 to 1);
  alias a is v(0);
  shared variable count : work.counting.counter;
begin
end architecture;
entity top is
  port (o : out bit_vector(0 to 3));
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  by_alias : o(0) <= << signal .top.u.a : bit >>;
  packaged : o(1) <= << signal .top.u.pk.s : bit >>;
  longer : o(2) <= << signal .top.u.v : bit_vector(0 to 2) >>(0);
  missing : process begin
    o(3) <= << signal .top.u.none : bit >>;
    wait;
  end process;
  variables : process
    alias c is << variable .top.u.count : work.counting.counter >>;
  begin
    c.add(1);
    wait;
  end process;
end architecture;
