package gen_pkg is
  type shifter_kind is (LOGARITHMIC, BARREL, BYPASS);

  function clog2(n : positive) return natural;
  function lane_width(lane : natural; base : positive) return positive;
  function lane_offset(lane : natural; base : positive) return natural;
  function total_width(lanes : natural; base : positive) return natural;
  function kind_for(lane : natural) return shifter_kind;
end package gen_pkg;

package body gen_pkg is
  function clog2(n : positive) return natural is
  begin
    if n = 1 then
      return 0;
    end if;
    return clog2((n + 1) / 2) + 1;
  end function;

  function lane_width(lane : natural; base : positive) return positive is
  begin
    return base * 2 ** (lane mod 3);
  end function;

  function lane_offset(lane : natural; base : positive) return natural is
    variable offset : natural := 0;
  begin
    for i in 0 to lane - 1 loop
      offset := offset + lane_width(i, base);
    end loop;
    return offset;
  end function;

  function total_width(lanes : natural; base : positive) return natural is
  begin
    return lane_offset(lanes, base);
  end function;

  function kind_for(lane : natural) return shifter_kind is
  begin
    return shifter_kind'val(lane mod (shifter_kind'pos(shifter_kind'high) + 1));
  end function;
end package body gen_pkg;
