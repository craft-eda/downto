-- A type mark in parentheses is an expression and no subtype indication, so
-- it is no actual of a generic type (LRM 6.3, 6.5.7.2). The error is reported
-- at the actual, and what the generic type denotes is unknown because of it in
-- a design entity, a component, a block and through the generic of a component
-- that a binding indication hands on (DS-12). An attribute that denotes a
-- subtype is no exception.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: DT0601
-- CHECK: unit 0: work.leaf(a)
-- CHECK: unknown [[T0:[0-9]+]]: what generic type t denotes: error, DT0350 at t.vhd:456..461: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK: generic t : type is unknown [[T0]] at
-- CHECK-NEXT: port z : in unknown
-- CHECK: unit 1: work.leaf(a)
-- CHECK: unknown [[T1:[0-9]+]]: what generic type t denotes: error, DT0350 at t.vhd:536..547: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK: generic t : type is unknown [[T1]] at
-- CHECK-NEXT: port z : in unknown
-- CHECK: unit 2: work.leaf(a)
-- CHECK: unknown [[T2:[0-9]+]]: what generic type t denotes: error, DT0350 at t.vhd:601..608: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK: generic t : type is unknown [[T2]] at
-- CHECK-NEXT: port z : in unknown
-- CHECK: unit 3: work.leaf(a)
-- CHECK: unknown [[T3:[0-9]+]]: what generic type t denotes: error, DT0350 at t.vhd:339..342: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK: generic t : type is unknown [[T3]] at
-- CHECK-NEXT: port z : in unknown
-- CHECK: unit 4: work.top(a)
-- CHECK: unknown [[T4:[0-9]+]]: what generic type t denotes: error, DT0350 at t.vhd:745..750: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK: block 1 b in 0
-- CHECK-NEXT: generic t : type is unknown [[T4]] at
-- CHECK-NOT: warning[
-- CHECK: t.vhd:339..342: error[DT0350]
-- CHECK: t.vhd:456..461: error[DT0350]
-- CHECK: t.vhd:536..547: error[DT0350]
-- CHECK: t.vhd:601..608: error[DT0350]
-- CHECK: t.vhd:745..750: error[DT0350]
-- CHECK-NOT: error[
-- FILE: t.vhd
entity leaf is
  generic (type t);
  port (z : in t);
end entity;
architecture a of leaf is
  signal s : t;
begin
end architecture;
entity top is
end entity;
architecture a of top is
  component part is
    generic (type t);
    port (z : in t);
  end component;
  signal w : bit;
  for bound : part use entity work.leaf generic map (t => (t)) port map (z => z);
  for local : part use entity work.leaf;
begin
  direct : entity work.leaf generic map (t => (bit)) port map (z => w);
  attribute_name : entity work.leaf generic map (t => (w'subtype)) port map (z => w);
  local : part generic map (t => ((bit))) port map (z => w);
  bound : part generic map (t => bit) port map (z => w);
  b : block is
    generic (type t);
    generic map (t => (bit));
    port (z : in t);
    port map (z => w);
  begin
  end block;
end architecture;
