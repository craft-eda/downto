-- User-defined resolution for a shared bus: a four-valued wire type with a
-- resolved subtype, a lane array with element resolution, a resolved
-- request record, and a status record whose elements resolve separately.
package res_pkg is
  -- A wire that agents either leave floating or drive low or high.
  type wire_t is (FLOAT, LOW, HIGH, CONFLICT);
  type wire_vector is array (natural range <>) of wire_t;

  function resolve_wire (drivers : wire_vector) return wire_t;
  subtype rwire is resolve_wire wire_t;

  -- Lanes resolved one element at a time.
  type lane_array is array (natural range <>) of wire_t;
  subtype rlanes is (resolve_wire) lane_array;

  -- Reads a wire with a pull-up: a floating wire reads high.
  function sense (w : wire_t) return bit;

  -- A bus request. At most one agent drives a valid request at a time.
  type request_t is record
    valid : boolean;
    owner : natural;
    addr  : natural range 0 to 255;
    data  : integer;
  end record request_t;
  type request_vector is array (natural range <>) of request_t;

  constant NO_REQUEST : request_t := (valid => false, owner => 0, addr => 0, data => 0);
  -- The value of a request signal with several valid drivers.
  constant COLLISION  : request_t := (valid => false, owner => natural'high, addr => 255,
                                      data => integer'low);

  function resolve_request (drivers : request_vector) return request_t;
  subtype rrequest is resolve_request request_t;

  -- Agent status: one busy flag for the whole bus and a total error count.
  -- The resolution combines the elements separately: any busy driver makes
  -- the bus busy, and the error counts add up.
  type status_t is record
    busy   : boolean;
    errors : natural;
  end record status_t;
  type status_vector is array (natural range <>) of status_t;

  function combine_status (drivers : status_vector) return status_t;
  subtype rstatus is combine_status status_t;
end package res_pkg;

package body res_pkg is
  function resolve_wire (drivers : wire_vector) return wire_t is
    variable result : wire_t := FLOAT;
  begin
    for i in drivers'range loop
      case drivers(i) is
        when FLOAT =>
          null;
        when CONFLICT =>
          return CONFLICT;
        when LOW | HIGH =>
          if result = FLOAT then
            result := drivers(i);
          elsif result /= drivers(i) then
            return CONFLICT;
          end if;
      end case;
    end loop;
    return result;
  end function resolve_wire;

  function sense (w : wire_t) return bit is
  begin
    case w is
      when LOW               => return '0';
      when HIGH | FLOAT      => return '1';
      when CONFLICT          => return '0';
    end case;
  end function sense;

  function resolve_request (drivers : request_vector) return request_t is
    variable result : request_t := NO_REQUEST;
    variable seen   : natural   := 0;
  begin
    for i in drivers'range loop
      if drivers(i).valid then
        seen   := seen + 1;
        result := drivers(i);
      end if;
    end loop;
    if seen > 1 then
      return COLLISION;
    end if;
    return result;
  end function resolve_request;

  function combine_status (drivers : status_vector) return status_t is
    variable result : status_t := (busy => false, errors => 0);
  begin
    for i in drivers'range loop
      result.busy   := result.busy or drivers(i).busy;
      result.errors := result.errors + drivers(i).errors;
    end loop;
    return result;
  end function combine_status;
end package body res_pkg;
