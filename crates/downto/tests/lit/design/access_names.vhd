-- A name leads from an access value to its object through a dereference, which
-- the design has also where the source leaves it out: before an element, an
-- index, a slice and an attribute (DS-16, LRM 8.1 to 8.6). An access value
-- alone stands for itself: it is assigned, compared, passed and deallocated
-- (LRM 5.4.3, 8.3, 9.2.3). `null` is a value (LRM 9.3.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(sim)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 4: link = work.top(sim).link access type 5
-- CHECK-NEXT: type 5: cell = work.top(sim).cell record (key : type 3; bits : type 2; after_it : type 4)
-- CHECK-NEXT: type 6: bit_vector = std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 7: ptr = work.top(sim).ptr access type 6
-- CHECK-NEXT: type 8: links = work.top(sim).links array (type 0 range <>) of type 4
-- CHECK-NEXT: type 9: links_ptr = work.top(sim).links_ptr access type 8
-- CHECK-NEXT: type 10: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 11: work.top(sim).cell record (key : type 3; bits : type 2; after_it : type 4)
-- CHECK-NEXT: type 12: std.standard.bit_vector array (type 0 range 8 to 11) of type 1
-- CHECK-NEXT: type 13: std.standard.bit_vector array (type 0 range 0 to 1) of type 1
-- CHECK-NEXT: type 14: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 15: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 16: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 17: std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: type 18: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 19: character = std.standard.character enumeration (256 literals) range nul to 'ÿ'
-- CHECK-NEXT: type 20: std.standard.string array (type 18 range 1 to 4) of type 19
-- CHECK-NEXT: type 21: std.standard.severity_level enumeration (note, warning, error, failure) range note to failure
-- CHECK-NEXT: type 22: std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 23: work.top(sim).ptr access type 2
-- CHECK-NEXT: type 24: std.standard.bit_vector array (type 0 range k downto 0) of type 1
-- CHECK-NEXT: type 25: work.top(sim).ptr access type 24
-- CHECK-NEXT: port n : in type 0, unresolved at
-- CHECK-NEXT: port q : out type 2, unresolved at
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: variable p : type 4 at
-- CHECK-NEXT: variable o : type 4 at
-- CHECK-NEXT: variable w : type 7 at
-- CHECK-NEXT: variable a : type 9 at
-- CHECK-NEXT: variable k : type 0 at
-- CHECK-NEXT: variable x : type 1 at
-- CHECK-NEXT: variable y : type 1 at
-- CHECK-NEXT: p := null
-- CHECK-NEXT: o := p
-- CHECK-NEXT: p.all.key := 1
-- CHECK-NEXT: p.all.key := (o.all.after_it.all.after_it.all.key + 1) : type 10
-- CHECK-NEXT: p.all := o.all
-- CHECK-NEXT: p.all := (key => 2, bits => "0000" (3 downto 0), after_it => null)
-- CHECK-NEXT: k := w.all'length : type 10
-- CHECK-NEXT: k := w.all'length : type 10
-- CHECK-NEXT: w.all(1) := w.all(k)
-- CHECK-NEXT: q <= w.all(8 to 11) as type 2
-- CHECK-NEXT: q <= w.all(k downto (k - 3)) as type 2
-- CHECK-NEXT: q <= p.all.bits
-- CHECK-NEXT: (x, y) := w.all(1 downto 0) as type 13
-- CHECK-NEXT: for i : type 10 in w.all'range(1) loop at
-- CHECK-NEXT: w.all(i) := (not w.all(i)) : type 15
-- CHECK-NEXT: a.all(n) := p
-- CHECK-NEXT: a.all(a.all'low).all.after_it := a.all(1).all.after_it
-- CHECK-NEXT: k := subprogram 0(p).all.key
-- CHECK-NEXT: call subprogram 1(w.all)
-- CHECK-NEXT: call subprogram 2(p.all.bits)
-- CHECK-NEXT: call subprogram 3(p, 3)
-- CHECK-NEXT: call subprogram 4(p.all.after_it, n)
-- CHECK-NEXT: if ((p = null) or (null /= o)) : type 16
-- CHECK-NEXT: call deallocate(p.all.after_it)
-- CHECK-NEXT: call deallocate(w)
-- CHECK-NEXT: wait until (w.all(0) = '1') : type 16 for 1000000 fs
-- CHECK-NEXT: report "last" (1 to 4) severity failure
-- CHECK-NEXT: subprogram 0: impure function work.top(sim).next_of[work.top(sim).link return work.top(sim).link] return type 4 in block 0 at
-- CHECK-NEXT: parameter l : variable in type 4 at
-- CHECK-NEXT: return value l.all.after_it
-- CHECK-NEXT: subprogram 1: procedure work.top(sim).clear[std.standard.bit_vector] in block 0 at
-- CHECK-NEXT: parameter v : variable inout type 6 at
-- CHECK-NEXT: v := (v'range(1) => '0') : type 22
-- CHECK-NEXT: subprogram 2: procedure work.top(sim).clear[std.standard.bit_vector] in block 0 at
-- CHECK-NEXT: parameter v : variable inout type 2 at
-- CHECK-NEXT: v := "0000" (3 downto 0)
-- CHECK-NEXT: subprogram 3: procedure work.top(sim).find[work.top(sim).link, std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter l : variable inout type 4 at
-- CHECK-NEXT: parameter k : constant in type 3 = 3 at
-- CHECK-NEXT: variable own : type 23 at
-- CHECK-NEXT: while (l /= null) : type 16 loop
-- CHECK-NEXT: exit 0 when (l.all.key = 3) : type 16
-- CHECK-NEXT: l := l.all.after_it
-- CHECK-NEXT: own.all(3) := '1'
-- CHECK-NEXT: subprogram 4: procedure work.top(sim).find[work.top(sim).link, std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter l : variable inout type 4 at
-- CHECK-NEXT: parameter k : constant in type 3 at
-- CHECK-NEXT: variable own : type 25 at
-- CHECK-NEXT: while (l /= null) : type 16 loop
-- CHECK-NEXT: exit 0 when (l.all.key = k) : type 16
-- CHECK-NEXT: l := l.all.after_it
-- CHECK-NEXT: own.all(k) := '1'
-- FILE: t.vhd
entity top is
  port (n : in natural; q : out bit_vector(3 downto 0));
end entity;
architecture sim of top is
  type cell;
  type link is access cell;
  type cell is record
    key : integer;
    bits : bit_vector(3 downto 0);
    after_it : link;
  end record;
  type ptr is access bit_vector;
  type links is array (natural range <>) of link;
  type links_ptr is access links;
  impure function next_of(variable l : in link) return link is
  begin
    return l.after_it;
  end function;
  procedure clear(variable v : inout bit_vector) is
  begin
    v := (v'range => '0');
  end procedure;
  procedure find(variable l : inout link; k : integer) is
    variable own : ptr(k downto 0);
  begin
    while l /= null loop
      exit when l.key = k;
      l := l.after_it;
    end loop;
    own(k) := '1';
  end procedure;
begin
  process
    variable p, o : link;
    variable w : ptr;
    variable a : links_ptr;
    variable k : natural;
    variable x, y : bit;
    alias same : link is p;
  begin
    p := null;
    o := p;
    p.key := 1;
    p.all.key := o.after_it.after_it.key + 1;
    p.all := o.all;
    p.all := (key => 2, bits => "0000", after_it => null);
    k := w'length;
    k := w.all'length;
    w(1) := w.all(k);
    q <= w(8 to 11);
    q <= w(k downto k - 3);
    q <= p.bits;
    (x, y) := w(1 downto 0);
    for i in w'range loop
      w(i) := not w(i);
    end loop;
    a(n) := p;
    a(a'low).after_it := a.all(1).after_it;
    k := next_of(p).key;
    clear(w.all);
    clear(p.bits);
    find(same, 3);
    find(p.after_it, n);
    if p = null or null /= o then
      deallocate(p.after_it);
      deallocate(w);
    end if;
    wait until w(0) = '1' for 1 ns;
    report "last" severity failure;
  end process;
end architecture;
