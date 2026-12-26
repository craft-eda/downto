-- An instance of h made of the generic package of the block around it, passed
-- on as an instance of g, which it is not (LRM 6.5.7.2), without end: by two
-- design entities that instantiate each other (ea, eb), through two generic
-- packages (ec), a component (ed), a binding indication (ef) and a block
-- statement (eg). The generic of the first of each is known. Each is an error
-- once, and each hierarchy ends at the depth limit.
-- RUN: not downto elab --max-depth 2 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   u1: work.ea(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : integer = 1
-- CHECK-NEXT:     rr: work.eb(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic d : integer = 0
-- CHECK-NEXT:       rr: not elaborated
-- CHECK-NEXT:   u2: work.ec(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : integer = 1
-- CHECK-NEXT:     rr: work.ec(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic d : integer = 0
-- CHECK-NEXT:       rr: not elaborated
-- CHECK-NEXT:   u3: work.ed(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : integer = 1
-- CHECK-NEXT:     rr: work.ed(a) [component ed]
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic d : integer = 0
-- CHECK-NEXT:       rr: not elaborated
-- CHECK-NEXT:   u4: work.ef(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : integer = 1
-- CHECK-NEXT:     rr: work.ef(a) [component ce]
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic d : integer = 0
-- CHECK-NEXT:       rr: not elaborated
-- CHECK-NEXT:   u5: work.eg(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : integer = 1
-- CHECK-NEXT:     b: block
-- CHECK-NEXT:       generic r : ?
-- CHECK-NEXT:       rr: work.eg(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         generic d : integer = 0
-- CHECK-NEXT:         b: block
-- CHECK-NEXT:           generic r : ?
-- CHECK-NEXT:           rr: not elaborated
-- CHECK-NEXT: t.vhd:521..523: error[DT0350]: hh is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:649..656: error[DT0434]: this instance is at depth 3, deeper than the limit of 2 (in instance :top:u1:rr:rr)
-- CHECK-NEXT: t.vhd:675..677: error[DT0350]: hh is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:949..956: error[DT0434]: this instance is at depth 3, deeper than the limit of 2 (in instance :top:u2:rr:rr)
-- CHECK-NEXT: t.vhd:975..977: error[DT0350]: hh is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:1304..1306: error[DT0434]: this instance is at depth 3, deeper than the limit of 2 (in instance :top:u3:rr:rr)
-- CHECK-NEXT: t.vhd:1325..1327: error[DT0350]: hh is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:1613..1615: error[DT0350]: hh is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:1653..1655: error[DT0434]: this instance is at depth 3, deeper than the limit of 2 (in instance :top:u4:rr:rr)
-- CHECK-NEXT: t.vhd:1972..1979: error[DT0434]: this instance is at depth 3, deeper than the limit of 2 (in instance :top:u5:b:rr:b:rr)
-- CHECK-NEXT: t.vhd:1998..2000: error[DT0350]: hh is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
end package;
package h is
  generic (package p is new work.g generic map (<>));
end package;
package h2 is
  generic (package p is new work.h generic map (<>));
end package;
entity ea is generic (package p is new work.g generic map (<>); d : integer := 1); end entity;
entity eb is generic (package p is new work.g generic map (<>); d : integer := 1); end entity;
architecture a of ea is
  package hh is new work.h generic map (p => p);
begin
  rr : entity work.eb generic map (p => hh, d => d - 1);
end architecture;
architecture a of eb is
  package hh is new work.h generic map (p => p);
begin
  rr : entity work.ea generic map (p => hh, d => d - 1);
end architecture;
entity ec is generic (package p is new work.g generic map (<>); d : integer := 1); end entity;
architecture a of ec is
  package h1 is new work.h generic map (p => p);
  package hh is new work.h2 generic map (p => h1);
begin
  rr : entity work.ec generic map (p => hh, d => d - 1);
end architecture;
entity ed is generic (package p is new work.g generic map (<>); d : integer := 1); end entity;
architecture a of ed is
  component ed is generic (package p is new work.g generic map (<>); d : integer := 1); end component;
  package hh is new work.h generic map (p => p);
begin
  rr : component ed generic map (p => hh, d => d - 1);
end architecture;
entity ef is generic (package p is new work.g generic map (<>); d : integer := 1); end entity;
architecture a of ef is
  component ce is end component;
  package hh is new work.h generic map (p => p);
  for all : ce use entity work.ef generic map (p => hh, d => d - 1);
begin
  rr : component ce;
end architecture;
entity eg is generic (package p is new work.g generic map (<>); d : integer := 1); end entity;
architecture a of eg is
begin
  b : block is
    generic (package r is new work.g generic map (<>));
    generic map (r => p);
    package hh is new work.h generic map (p => r);
  begin
    rr : entity work.eg generic map (p => hh, d => d - 1);
  end block;
end architecture;
entity top is generic (n : natural := 3); end entity;
architecture a of top is
  package l is new work.g generic map (w => n);
begin
  u1 : entity work.ea generic map (l);
  u2 : entity work.ec generic map (l);
  u3 : entity work.ed generic map (l);
  u4 : entity work.ef generic map (l);
  u5 : entity work.eg generic map (l);
end architecture;
