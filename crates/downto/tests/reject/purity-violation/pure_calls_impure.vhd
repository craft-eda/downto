package prbs_pkg is
  signal seed_reg : natural := 1;
  impure function next_value return natural;
  function scramble(seed : natural) return natural;
  function first_values(seed : natural) return natural;
end package prbs_pkg;

package body prbs_pkg is
  impure function next_value return natural is
  begin
    return (seed_reg * 69069 + 1) mod 65536;
  end function;

  function scramble(seed : natural) return natural is
  begin
    return (seed * 69069 + 1) mod 65536;
  end function;

  function first_values(seed : natural) return natural is
  begin
    if seed = 0 then
      return 1;
    end if;
    return next_value;
  end function;
end package body prbs_pkg;
