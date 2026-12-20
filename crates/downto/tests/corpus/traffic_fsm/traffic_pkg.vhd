package traffic_pkg is
  type phase is (NS_GREEN, NS_YELLOW, NS_CLEAR, EW_GREEN, EW_YELLOW, EW_CLEAR);
  type phase_times is array (phase) of time;
  type phase_counts is array (phase) of natural;

  attribute encoding : string;
  attribute encoding of phase : type is "gray";

  subtype lamp_bits is bit_vector(2 downto 0);
  attribute lamp_code : lamp_bits;
  attribute lamp_code of NS_GREEN [return phase] : literal is "001";
  attribute lamp_code of NS_YELLOW [return phase] : literal is "010";
  attribute lamp_code of EW_GREEN [return phase] : literal is "001";
  attribute lamp_code of EW_YELLOW [return phase] : literal is "010";

  type lamp is record
    red, yellow, green : bit;
  end record lamp;

  constant RED_LAMP : lamp := (red => '1', others => '0');

  constant DEFAULT_TIMES : phase_times := (
    NS_GREEN  => 25 sec,
    EW_GREEN  => 20 sec,
    NS_YELLOW | EW_YELLOW => 3 sec,
    others    => 1500 ms);

  function to_counts(t : phase_times; tick : time) return phase_counts;
  function longest(c : phase_counts) return natural;
  function following(p : phase) return phase;
  function preceding(p : phase) return phase;
  function is_green(p : phase) return boolean;
  function lamp_of(p : phase; north_south : boolean) return lamp;
end package traffic_pkg;

package body traffic_pkg is
  function to_counts(t : phase_times; tick : time) return phase_counts is
    variable c : phase_counts;
  begin
    for p in phase loop
      c(p) := t(p) / tick;
      assert c(p) > 0
        report phase'image(p) & " shorter than one tick" severity failure;
    end loop;
    return c;
  end function;

  function longest(c : phase_counts) return natural is
    variable m : natural := 0;
  begin
    for p in c'range loop
      if c(p) > m then
        m := c(p);
      end if;
    end loop;
    return m;
  end function;

  function following(p : phase) return phase is
  begin
    if p = phase'high then
      return phase'low;
    end if;
    return phase'succ(p);
  end function;

  function preceding(p : phase) return phase is
  begin
    if p = phase'left then
      return phase'right;
    end if;
    return phase'pred(p);
  end function;

  function is_green(p : phase) return boolean is
  begin
    return p = NS_GREEN or p = EW_GREEN;
  end function;

  function lamp_of(p : phase; north_south : boolean) return lamp is
    constant mine : boolean := (phase'pos(p) < phase'pos(EW_GREEN)) = north_south;
  begin
    if not mine then
      return RED_LAMP;
    end if;
    case p is
      when NS_GREEN | EW_GREEN   => return (green => '1', others => '0');
      when NS_YELLOW | EW_YELLOW => return (yellow => '1', others => '0');
      when others                => return RED_LAMP;
    end case;
  end function;
end package body traffic_pkg;
