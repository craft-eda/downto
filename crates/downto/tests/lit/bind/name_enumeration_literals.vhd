-- Enumeration literals are overloadable (LRM 5.2.2.1); literals of two types
-- with the same spelling are both visible and stay a candidate set, while a
-- literal of one type denotes it alone.
-- RUN: downto bind --candidates --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 127..132 light -> work.e(a).light@type
-- CHECK-NEXT: 136..141 amber -> work.e(a).amber@literal
-- CHECK-NEXT: 158..162 flag -> work.e(a).flag@type
-- CHECK-NEXT: 166..169 red -> overloaded(2)
-- CHECK-NEXT: work.e(a).red[1]@literal
-- CHECK-NEXT: work.e(a).red[2]@literal
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type light is (red, amber, green);
  type flag is (red, blue);
  constant l : light := amber;
  constant f : flag := red;
begin
end architecture;
