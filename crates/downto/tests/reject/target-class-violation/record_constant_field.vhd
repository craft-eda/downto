package serial_cfg is
  type parity_t is (none, even, odd);
  type port_cfg is record
    baud   : positive;
    bits   : positive range 5 to 9;
    parity : parity_t;
  end record;
  constant DEFAULT_CFG : port_cfg := (baud => 115_200, bits => 8, parity => none);
  function for_modem(baud : positive) return port_cfg;
end package serial_cfg;

package body serial_cfg is
  function for_modem(baud : positive) return port_cfg is
    variable cfg : port_cfg := DEFAULT_CFG;
  begin
    cfg.baud := baud;
    if baud < 9_600 then
      cfg.bits := 7;
      DEFAULT_CFG.parity := odd;
    end if;
    return cfg;
  end function;
end package body serial_cfg;
