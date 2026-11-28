pub fn evaluate(expression: &str) -> Result<f64, String>
{
    let mut parser = Parser
    {
        input: expression.as_bytes(),
        position: 0,
    };

    let result = parser.parse_expression()?;

    parser.skip_whitespace();

    if parser.position < parser.input.len()
    {
        return Err("unexpected character".to_string());
    }

    if !result.is_finite()
    {
        return Err("result too large".to_string());
    }

    Ok(result)
}

struct Parser<'a>
{
    input: &'a [u8],
    position: usize,
}

impl Parser<'_>
{
    fn parse_expression(&mut self) -> Result<f64, String>
    {
        let mut result = self.parse_term()?;

        loop
        {
            self.skip_whitespace();

            if self.consume(b'+')
            {
                result += self.parse_term()?;
            }
            else if self.consume(b'-')
            {
                result -= self.parse_term()?;
            }
            else
            {
                break;
            }
        }

        Ok(result)
    }

    fn parse_term(&mut self) -> Result<f64, String>
    {
        let mut result = self.parse_unary()?;

        loop
        {
            self.skip_whitespace();

            if self.consume(b'*')
            {
                result *= self.parse_unary()?;
            }
            else if self.consume(b'/')
            {
                let divisor = self.parse_unary()?;

                if divisor == 0.0
                {
                    return Err("division by zero".to_string());
                }

                result /= divisor;
            }
            else
            {
                break;
            }
        }

        Ok(result)
    }

    fn parse_unary(&mut self) -> Result<f64, String>
    {
        self.skip_whitespace();

        if self.consume(b'+')
        {
            self.parse_unary()
        }
        else if self.consume(b'-')
        {
            Ok(-self.parse_unary()?)
        }
        else
        {
            self.parse_primary()
        }
    }

    fn parse_primary(&mut self) -> Result<f64, String>
    {
        self.skip_whitespace();

        if self.consume(b'(')
        {
            let result = self.parse_expression()?;

            self.skip_whitespace();

            if !self.consume(b')')
            {
                return Err("missing closing bracket".to_string());
            }

            return Ok(result);
        }

        self.parse_number()
    }

    fn parse_number(&mut self) -> Result<f64, String>
    {
        self.skip_whitespace();

        let start = self.position;
        let mut has_digit = false;
        let mut has_dot = false;

        while let Some(&byte) = self.input.get(self.position)
        {
            if byte.is_ascii_digit()
            {
                has_digit = true;
                self.position += 1;
            }
            else if byte == b'.' && !has_dot
            {
                has_dot = true;
                self.position += 1;
            }
            else
            {
                break;
            }
        }

        if !has_digit
        {
            return Err("expected a number".to_string());
        }

        let number = std::str::from_utf8(&self.input[start..self.position])
            .map_err(|_| "invalid number".to_string())?
            .parse::<f64>()
            .map_err(|_| "invalid number".to_string())?;

        Ok(number)
    }

    fn skip_whitespace(&mut self)
    {
        while let Some(&byte) = self.input.get(self.position)
        {
            if byte.is_ascii_whitespace()
            {
                self.position += 1;
            }
            else
            {
                break;
            }
        }
    }

    fn consume(&mut self, expected: u8) -> bool
    {
        if self.input.get(self.position) == Some(&expected)
        {
            self.position += 1;
            true
        }
        else
        {
            false
        }
    }
}
