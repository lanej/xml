# LSP Manual Test Results

**Date**: _____________
**Tester**: _____________
**Neovim Version**: _____________
**LSP Server**: xml v0.1.0

## Results

### 1. Basic Connection
- [ ] PASS / FAIL
- **Notes**:


---

### 2. Validation/Diagnostics
- [ ] PASS / FAIL
- **Expected**: Errors shown for unclosed tags and mismatched tags in `invalid.xml`
- **Notes**:


---

### 3. Formatting
- [ ] PASS / FAIL
- **Expected**: Unformatted XML becomes pretty-printed with 2-space indentation
- **Notes**:


---

### 4. Document Symbols
- [ ] PASS / FAIL
- **Expected**: Hierarchical tree of elements with attributes
- **Notes**:


---

### 5. Folding Ranges
- [ ] PASS / FAIL
- **Expected**: Can fold/unfold multi-line elements
- **Notes**:


---

### 6. Hover Information
- [ ] PASS / FAIL
- **Expected**: Shows element path, attributes, namespace, children on hover
- **Notes**:


---

### 7. Code Completion

#### 7a. Closing Tags
- [ ] PASS / FAIL
- **Expected**: After typing `</`, suggests most recent unclosed tag
- **Notes**:


#### 7b. Element Names
- [ ] PASS / FAIL
- **Expected**: After typing `<`, suggests element names from document
- **Notes**:


#### 7c. Attributes
- [ ] PASS / FAIL
- **Expected**: After typing `<element `, suggests attributes
- **Notes**:


---

## Issues Found

### Issue 1
- **Severity**: Critical / Major / Minor
- **Feature**: _____________
- **Description**:


- **Steps to Reproduce**:
  1.
  2.
  3.

- **Expected**:


- **Actual**:


---

### Issue 2
(Add more as needed)

---

## Performance Notes

- **Responsiveness**: Fast / Acceptable / Slow
- **Diagnostics Speed**: _____________
- **Formatting Speed**: _____________
- **Completion Latency**: _____________

---

## Overall Assessment

- [ ] All core features working
- [ ] Ready for production
- [ ] Needs fixes before production
- [ ] Needs enhancements

**Summary**:






**Recommendations**:
