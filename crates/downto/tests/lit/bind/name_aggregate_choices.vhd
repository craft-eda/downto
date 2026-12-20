-- A choice of an aggregate that is a simple name names a record element
-- (LRM 9.3.3.2) or is an index expression (LRM 9.3.3.3), which only the
-- aggregate's type tells apart, so it is deferred even when a declaration of
-- that name is visible. Element values and other choices resolve.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 81..88 integer -> std.standard.integer@type
-- CHECK-NEXT: 136..143 integer -> std.standard.integer@type
-- CHECK-NEXT: 164..171 integer -> std.standard.integer@type
-- CHECK-NEXT: 193..196 rec -> work.e(a).rec@type
-- CHECK-NEXT: 201..203 lo -> deferred(choice)
-- CHECK-NEXT: 210..212 hi -> deferred(choice)
-- CHECK-NEXT: 216..221 first -> work.e(a).first@constant
-- CHECK-NEXT: 239..242 arr -> work.e(a).arr@type
-- CHECK-NEXT: 247..252 first -> deferred(choice)
-- CHECK-NEXT: 288..291 arr -> work.e(a).arr@type
-- CHECK-NEXT: 306..311 first -> work.e(a).first@constant
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type rec is record
    lo, hi : integer;
  end record;
  type arr is array (0 to 3) of integer;
  constant first : integer := 0;
  constant r : rec := (lo => 1, hi => first);
  constant v : arr := (first => 5, 1 to 3 => 0);
  constant w : arr := (others => first);
begin
end architecture;
