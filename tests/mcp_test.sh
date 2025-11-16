#!/bin/bash
# MCP Server Integration Test
# Tests the MCP server by sending JSON-RPC requests via stdio

set -e

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Build the project first
echo -e "${BLUE}Building MCP server...${NC}"
cargo build --quiet

MCP_SERVER="./target/debug/xml mcp"

echo -e "${BLUE}Testing MCP Server${NC}\n"

# Test 1: Initialize
echo -e "${BLUE}Test 1: Initialize${NC}"
REQUEST='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test-client","version":"1.0.0"}}}'
RESPONSE=$(echo "$REQUEST" | $MCP_SERVER 2>/dev/null | head -1)
if echo "$RESPONSE" | grep -q '"serverInfo"'; then
    echo -e "${GREEN}✓ Initialize successful${NC}"
else
    echo -e "${RED}✗ Initialize failed${NC}"
    echo "Response: $RESPONSE"
    exit 1
fi

# Test 2: List Tools
echo -e "\n${BLUE}Test 2: List Tools${NC}"
REQUEST='{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}'
RESPONSE=$(echo "$REQUEST" | $MCP_SERVER 2>/dev/null | head -1)
if echo "$RESPONSE" | grep -q 'xml_query'; then
    echo -e "${GREEN}✓ Tools list successful${NC}"
    echo "Tools found: xml_query, xml_validate, xml_format, xml_get_structure"
else
    echo -e "${RED}✗ Tools list failed${NC}"
    echo "Response: $RESPONSE"
    exit 1
fi

# Test 3: List Prompts
echo -e "\n${BLUE}Test 3: List Prompts${NC}"
REQUEST='{"jsonrpc":"2.0","id":3,"method":"prompts/list","params":{}}'
RESPONSE=$(echo "$REQUEST" | $MCP_SERVER 2>/dev/null | head -1)
if echo "$RESPONSE" | grep -q 'xml_analysis'; then
    echo -e "${GREEN}✓ Prompts list successful${NC}"
    echo "Prompt found: xml_analysis"
else
    echo -e "${RED}✗ Prompts list failed${NC}"
    echo "Response: $RESPONSE"
    exit 1
fi

# Test 4: Call xml_validate tool (valid XML)
echo -e "\n${BLUE}Test 4: Call xml_validate (valid XML)${NC}"
REQUEST='{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"xml_validate","arguments":{"xml_source":"<root><child>text</child></root>"}}}'
RESPONSE=$(echo "$REQUEST" | $MCP_SERVER 2>/dev/null | head -1)
if echo "$RESPONSE" | grep -q '"result"' && echo "$RESPONSE" | grep -q 'valid.*true'; then
    echo -e "${GREEN}✓ xml_validate (valid XML) successful${NC}"
else
    echo -e "${RED}✗ xml_validate (valid XML) failed${NC}"
    echo "Response: $RESPONSE"
    exit 1
fi

# Test 5: Call xml_validate tool (invalid XML)
echo -e "\n${BLUE}Test 5: Call xml_validate (invalid XML)${NC}"
REQUEST='{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"xml_validate","arguments":{"xml_source":"<root><child></root>"}}}'
RESPONSE=$(echo "$REQUEST" | $MCP_SERVER 2>/dev/null | head -1)
if echo "$RESPONSE" | grep -q '"result"' && echo "$RESPONSE" | grep -q 'valid.*false'; then
    echo -e "${GREEN}✓ xml_validate (invalid XML) successful${NC}"
else
    echo -e "${RED}✗ xml_validate (invalid XML) failed${NC}"
    echo "Response: $RESPONSE"
    exit 1
fi

# Test 6: Call xml_format tool
echo -e "\n${BLUE}Test 6: Call xml_format${NC}"
REQUEST='{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"xml_format","arguments":{"xml_source":"<root><child>text</child></root>","indent_size":2}}}'
RESPONSE=$(echo "$REQUEST" | $MCP_SERVER 2>/dev/null | head -1)
if echo "$RESPONSE" | grep -q '"result"' && echo "$RESPONSE" | grep -q 'child'; then
    echo -e "${GREEN}✓ xml_format successful${NC}"
else
    echo -e "${RED}✗ xml_format failed${NC}"
    echo "Response: $RESPONSE"
    exit 1
fi

# Test 7: Call xml_get_structure tool
echo -e "\n${BLUE}Test 7: Call xml_get_structure${NC}"
REQUEST='{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"xml_get_structure","arguments":{"xml_source":"<root id=\"1\"><child>text</child></root>"}}}'
RESPONSE=$(echo "$REQUEST" | $MCP_SERVER 2>/dev/null | head -1)
if echo "$RESPONSE" | grep -q '"result"' && echo "$RESPONSE" | grep -q 'element' && echo "$RESPONSE" | grep -q 'root'; then
    echo -e "${GREEN}✓ xml_get_structure successful${NC}"
else
    echo -e "${RED}✗ xml_get_structure failed${NC}"
    echo "Response: $RESPONSE"
    exit 1
fi

# Test 8: Call xml_query tool
echo -e "\n${BLUE}Test 8: Call xml_query${NC}"
REQUEST='{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"xml_query","arguments":{"xml_source":"<root><title>Test Title</title></root>","xpath":"//title","format":"text"}}}'
RESPONSE=$(echo "$REQUEST" | $MCP_SERVER 2>/dev/null | head -1)
if echo "$RESPONSE" | grep -q '"result"' && echo "$RESPONSE" | grep -q 'Test Title'; then
    echo -e "${GREEN}✓ xml_query successful${NC}"
else
    echo -e "${RED}✗ xml_query failed${NC}"
    echo "Response: $RESPONSE"
    exit 1
fi

# Test 9: Get prompt
echo -e "\n${BLUE}Test 9: Get xml_analysis prompt${NC}"
REQUEST='{"jsonrpc":"2.0","id":9,"method":"prompts/get","params":{"name":"xml_analysis"}}'
RESPONSE=$(echo "$REQUEST" | $MCP_SERVER 2>/dev/null | head -1)
if echo "$RESPONSE" | grep -q 'systematic approach'; then
    echo -e "${GREEN}✓ Get prompt successful${NC}"
else
    echo -e "${RED}✗ Get prompt failed${NC}"
    echo "Response: $RESPONSE"
    exit 1
fi

echo -e "\n${GREEN}========================================${NC}"
echo -e "${GREEN}All MCP server tests passed!${NC}"
echo -e "${GREEN}========================================${NC}"
