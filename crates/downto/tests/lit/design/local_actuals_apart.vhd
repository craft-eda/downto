-- What a block of a generate statement declares can read its parameter, so
-- the instances in two such blocks share no unit where a generic denotes a
-- package instance (package_one, nested, outer, handed), a function of a
-- generic package (own) or a resolved subtype (type_one, of_net) of the
-- block. The two instances in one block do (DS-2, LRM 4.6, 6.5.3 to 6.5.5,
-- 14.5.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.of_package(a)
-- CHECK: generic p : package is work.mid(a).g.pi at
-- CHECK: unit 1: work.of_package(a)
-- CHECK: generic p : package is work.mid(a).g.po.inner at
-- CHECK: unit 2: work.of_package(a)
-- CHECK: generic p : package is work.mid(a).g.po.inner at
-- CHECK: unit 3: work.of_outer(a)
-- CHECK: generic p : package is work.mid(a).g.po at
-- CHECK-NEXT: instance u in block 0: unit 2 at
-- CHECK: unit 4: work.of_type(a)
-- CHECK: type 0: net = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: generic t : type is type 0 at
-- CHECK-NEXT: port d : in type 0, resolved by work.mid(a).g.wired[std.standard.bit_vector return std.standard.bit] at
-- CHECK: unit 5: work.of_package(a)
-- CHECK: generic p : package is work.mid(a).g.b.pb at
-- CHECK: unit 6: work.of_package(a)
-- CHECK: generic p : package is work.mid(a).g.pi at
-- CHECK: unit 7: work.of_package(a)
-- CHECK: generic p : package is work.mid(a).g.po.inner at
-- CHECK: unit 8: work.of_package(a)
-- CHECK: generic p : package is work.mid(a).g.po.inner at
-- CHECK: unit 9: work.of_outer(a)
-- CHECK: generic p : package is work.mid(a).g.po at
-- CHECK-NEXT: instance u in block 0: unit 8 at
-- CHECK: unit 10: work.of_type(a)
-- CHECK: type 0: net = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: generic t : type is type 0 at
-- CHECK-NEXT: port d : in type 0, resolved by work.mid(a).g.wired[std.standard.bit_vector return std.standard.bit] at
-- CHECK: unit 11: work.of_package(a)
-- CHECK: generic p : package is work.mid(a).g.b.pb at
-- CHECK: unit 12: work.mid(a)
-- CHECK: type 0: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: net = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 0 = 0 at
-- CHECK-NEXT: constant n of work.mid(a).g.pi : type 1 = 1 at
-- CHECK-NEXT: constant n of work.mid(a).g.po.inner : type 1 = 1 at
-- CHECK-NEXT: signal s : type 2, resolved by work.mid(a).g.wired[std.standard.bit_vector return std.standard.bit] at
-- CHECK-NEXT: block 2 b in 1: block at
-- CHECK-NEXT: generic h : subprogram is work.mid(a).g.f[return std.standard.integer] at
-- CHECK-NEXT: constant n of work.mid(a).g.b.pb : type 1 = 1 at
-- CHECK-NEXT: block 3 g in 0: for generate, i : type 0 = 1 at
-- CHECK-NEXT: constant n of work.mid(a).g.pi : type 1 = 1 at
-- CHECK-NEXT: constant n of work.mid(a).g.po.inner : type 1 = 1 at
-- CHECK-NEXT: signal s : type 2, resolved by work.mid(a).g.wired[std.standard.bit_vector return std.standard.bit] at
-- CHECK-NEXT: block 4 b in 3: block at
-- CHECK-NEXT: generic h : subprogram is work.mid(a).g.f[return std.standard.integer] at
-- CHECK-NEXT: constant n of work.mid(a).g.b.pb : type 1 = 1 at
-- CHECK-NEXT: instance package_one in block 1: unit 0 at
-- CHECK-NEXT: instance package_two in block 1: unit 0 at
-- CHECK-NEXT: instance nested in block 1: unit 1 at
-- CHECK-NEXT: instance outer in block 1: unit 3 at
-- CHECK-NEXT: instance type_one in block 1: unit 4 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: instance type_two in block 1: unit 4 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: instance handed in block 2: unit 5 at
-- CHECK-NEXT: instance package_one in block 3: unit 6 at
-- CHECK-NEXT: instance package_two in block 3: unit 6 at
-- CHECK-NEXT: instance nested in block 3: unit 7 at
-- CHECK-NEXT: instance outer in block 3: unit 9 at
-- CHECK-NEXT: instance type_one in block 3: unit 10 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: instance type_two in block 3: unit 10 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: instance handed in block 4: unit 11 at
-- CHECK: unit 13: work.of_package(a)
-- CHECK: generic p : package is work.by_component(a).g.pi at
-- CHECK: unit 14: work.of_package(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic p : package is new work.gp (n : type 0 = 0; f : subprogram is work.pack.f[return std.standard.integer]) at
-- CHECK: unit 15: work.of_type(a)
-- CHECK: type 0: net = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: generic t : type is type 0 at
-- CHECK-NEXT: port d : in type 0, resolved by work.by_component(a).g.wired[std.standard.bit_vector return std.standard.bit] at
-- CHECK: unit 16: work.of_package(a)
-- CHECK: generic p : package is work.by_component(a).g.pi at
-- CHECK: unit 17: work.of_package(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic p : package is new work.gp (n : type 0 = 0; f : subprogram is work.pack.f[return std.standard.integer]) at
-- CHECK: unit 18: work.of_type(a)
-- CHECK: type 0: net = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: generic t : type is type 0 at
-- CHECK-NEXT: port d : in type 0, resolved by work.by_component(a).g.wired[std.standard.bit_vector return std.standard.bit] at
-- CHECK: unit 19: work.by_component(a)
-- CHECK: type 0: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: net = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 0 = 0 at
-- CHECK-NEXT: constant n of work.by_component(a).g.pi : type 1 = 1 at
-- CHECK-NEXT: constant n of work.by_component(a).g.pj : type 1 = 0 at
-- CHECK-NEXT: signal s : type 2, resolved by work.by_component(a).g.wired[std.standard.bit_vector return std.standard.bit] at
-- CHECK-NEXT: block 2 g in 0: for generate, i : type 0 = 1 at
-- CHECK-NEXT: constant n of work.by_component(a).g.pi : type 1 = 1 at
-- CHECK-NEXT: constant n of work.by_component(a).g.pj : type 1 = 0 at
-- CHECK-NEXT: signal s : type 2, resolved by work.by_component(a).g.wired[std.standard.bit_vector return std.standard.bit] at
-- CHECK-NEXT: instance own in block 1: unit 13 [component work.by_component(a).of_package] at
-- CHECK-NEXT: instance again in block 1: unit 13 [component work.by_component(a).of_package] at
-- CHECK-NEXT: instance value_only in block 1: unit 14 [component work.by_component(a).of_package] at
-- CHECK-NEXT: instance of_net in block 1: unit 15 [component work.by_component(a).of_type] at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: instance own in block 2: unit 16 [component work.by_component(a).of_package] at
-- CHECK-NEXT: instance again in block 2: unit 16 [component work.by_component(a).of_package] at
-- CHECK-NEXT: instance value_only in block 2: unit 17 [component work.by_component(a).of_package] at
-- CHECK-NEXT: instance of_net in block 2: unit 18 [component work.by_component(a).of_type] at
-- CHECK-NEXT: port 0 => s
-- CHECK: unit 20: work.top(a)
-- CHECK: instance m in block 0: unit 12 at
-- CHECK-NEXT: instance c in block 0: unit 19 at
-- FILE: t.vhd
package gp is
  generic (n : integer := 0; function f return integer is <>);
end package;
package pack is
  function f return integer;
end package;
package body pack is
  function f return integer is
  begin
    return 0;
  end function;
end package body;
package outer_gp is
  generic (function f return integer is <>);
  package inner is new work.gp generic map (n => 1, f => f);
end package;
entity of_package is
  generic (package p is new work.gp generic map (<>));
end entity;
architecture a of of_package is
begin
end architecture;
entity of_outer is
  generic (package p is new work.outer_gp generic map (<>));
end entity;
architecture a of of_outer is
begin
  u : entity work.of_package generic map (p => p.inner);
end architecture;
entity of_type is
  generic (type t);
  port (d : in t);
end entity;
architecture a of of_type is
begin
end architecture;
entity mid is
end entity;
architecture a of mid is
begin
  g : for i in 0 to 1 generate
    function f return integer is
    begin
      return i;
    end function;
    function wired (list : bit_vector) return bit is
    begin
      return list(i);
    end function;
    subtype net is wired bit;
    package pi is new work.gp generic map (n => 1, f => f);
    package po is new work.outer_gp generic map (f => f);
    signal s : net;
  begin
    package_one : entity work.of_package generic map (p => pi);
    package_two : entity work.of_package generic map (p => pi);
    nested : entity work.of_package generic map (p => po.inner);
    outer : entity work.of_outer generic map (p => po);
    type_one : entity work.of_type generic map (t => net) port map (d => s);
    type_two : entity work.of_type generic map (t => net) port map (d => s);
    b : block
      generic (function h return integer);
      generic map (h => f);
      package pb is new work.gp generic map (n => 1, f => h);
    begin
      handed : entity work.of_package generic map (p => pb);
    end block;
  end generate;
end architecture;
entity by_component is
end entity;
architecture a of by_component is
  component of_package is
    generic (package p is new work.gp generic map (<>));
  end component;
  component of_type is
    generic (type t);
    port (d : in t);
  end component;
begin
  g : for i in 0 to 1 generate
    function f return integer is
    begin
      return i;
    end function;
    function wired (list : bit_vector) return bit is
    begin
      return list(i);
    end function;
    subtype net is wired bit;
    package pi is new work.gp generic map (n => 1, f => f);
    package pj is new work.gp generic map (n => i * 0, f => work.pack.f);
    signal s : net;
  begin
    own : of_package generic map (p => pi);
    again : of_package generic map (p => pi);
    value_only : of_package generic map (p => pj);
    of_net : of_type generic map (t => net) port map (d => s);
  end generate;
end architecture;
entity top is
end entity;
architecture a of top is
begin
  m : entity work.mid;
  c : entity work.by_component;
end architecture;
