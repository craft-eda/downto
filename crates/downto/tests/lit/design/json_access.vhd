-- The JSON of access types, `null` and a dereference, in the form that every
-- version of the format from 5 on has (DS-1, DS-16).
-- RUN: downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: "types":[{"base":{"declared":1},"mark":1,"kind":{"integer":{"range":{"static":[-2147483648,"to",2147483647]}}}},{"base":{"declared":0},"mark":0,"kind":{"access":{"designated":2}}},{"base":{"declared":2},"mark":2,"kind":{"record":{"fields":[{"name":"key","type":0},{"name":"after_it","type":1}]}}},
-- CHECK-SAME: "unknowns":[],
-- CHECK-SAME: "objects":[{"name":"p","kind":{"variable":{"shared":false}},"type":1,"init":null,
-- CHECK-SAME: "exprs":[{"type":1,"kind":{"object":0},"span":[1,221,226]},{"type":2,"kind":{"dereference":0},"span":[1,221,226]},{"type":0,"kind":{"field":{"prefix":1,"field":0}},"span":[1,221,226]},{"type":3,"kind":{"value":1},"span":[1,230,231]},{"type":1,"kind":{"object":0},"span":[1,237,238]},{"type":1,"kind":{"value":"null"},"span":[1,242,246]}],
-- FILE: t.vhd
entity top is
end entity;
architecture sim of top is
  type cell;
  type link is access cell;
  type cell is record
    key : integer;
    after_it : link;
  end record;
begin
  process
    variable p : link;
  begin
    p.key := 1;
    p := null;
    wait;
  end process;
end architecture;
