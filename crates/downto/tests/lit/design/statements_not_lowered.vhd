-- What a statement does with an allocator or an external name is not
-- lowered: the part is unknown, and the statements around it are there. A
-- function the process declares is a callee (DS-10, DS-12, LRM 8.7, 9.3.7).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: link = work.top(rtl).link access type 3
-- CHECK-NEXT: type 3: cell = work.top(rtl).cell record (value : type 1; after_it : type 2)
-- CHECK-NEXT: type 4: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 5: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned reads or makes an access value, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 1: what the statement does: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the target: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the target is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: port clk : in type 0, unresolved at
-- CHECK-NEXT: signal q : type 1, unresolved at
-- CHECK-NEXT: block 1 g in 0: block at
-- CHECK-NEXT: signal deep : type 0, unresolved at
-- CHECK-NEXT: process p in block 0: process on list clk at
-- CHECK-NEXT: variable head : type 2 at
-- CHECK-NEXT: variable n : type 1 at
-- CHECK-NEXT: head := unknown 0
-- CHECK-NEXT: head := null
-- CHECK-NEXT: n := head.all.value
-- CHECK-NEXT: head.all.after_it := head
-- CHECK-NEXT: if (head = null) : type 4
-- CHECK-NEXT: n := 1
-- CHECK-NEXT: call deallocate(head)
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: unknown 2 <= release out
-- CHECK-NEXT: n := subprogram 0(n) : type 1
-- CHECK-NEXT: q <= n
-- CHECK-NEXT: subprogram 0: function work.top(rtl).p.next_of[std.standard.integer return std.standard.integer] return type 1 in process 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: variable y : type 1 = x at
-- CHECK-NEXT: return value (y + 1) : type 5
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned reads or makes an access value, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (clk : in bit);
end entity;
architecture rtl of top is
  type cell;
  type link is access cell;
  type cell is record
    value : integer;
    after_it : link;
  end record;
  signal q : integer;
begin
  g : block is
    signal deep : bit;
  begin
  end block;
  p : process (clk)
    variable head : link;
    variable n : integer;
    alias seen is << signal .top.g.deep : bit >>;
    function next_of(x : integer) return integer is
      variable y : integer := x;
    begin
      return y + 1;
    end function;
  begin
    head := new cell'(3, null);
    head := null;
    n := head.value;
    head.after_it := head;
    if head = null then
      n := 1;
    end if;
    deallocate(head);
    << signal .top.g.deep : bit >> <= force '1';
    seen <= release out;
    n := next_of(n);
    q <= n;
  end process;
end architecture;
