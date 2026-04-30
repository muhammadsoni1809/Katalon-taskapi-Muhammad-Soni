import static com.kms.katalon.core.checkpoint.CheckpointFactory.findCheckpoint
import static com.kms.katalon.core.testcase.TestCaseFactory.findTestCase
import static com.kms.katalon.core.testdata.TestDataFactory.findTestData
import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import static com.kms.katalon.core.testobject.ObjectRepository.findWindowsObject
import com.kms.katalon.core.checkpoint.Checkpoint as Checkpoint
import com.kms.katalon.core.cucumber.keyword.CucumberBuiltinKeywords as CucumberKW
import com.kms.katalon.core.mobile.keyword.MobileBuiltInKeywords as Mobile
import com.kms.katalon.core.model.FailureHandling as FailureHandling
import com.kms.katalon.core.testcase.TestCase as TestCase
import com.kms.katalon.core.testdata.TestData as TestData
import com.kms.katalon.core.testng.keyword.TestNGBuiltinKeywords as TestNGKW
import com.kms.katalon.core.testobject.TestObject as TestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webui.keyword.WebUiBuiltInKeywords as WebUI
import com.kms.katalon.core.windows.keyword.WindowsBuiltinKeywords as Windows
import internal.GlobalVariable as GlobalVariable
import org.openqa.selenium.Keys as Keys

def respons = WS.sendRequest(findTestObject('Books/GET id Books', [('id') : '17']))

WS.verifyResponseStatusCode(respons, 200)

// ✅ static fields
WS.verifyElementPropertyValue(respons, 'id', id)
WS.verifyElementPropertyValue(respons, 'title', title)
WS.verifyElementPropertyValue(respons, 'pageCount', pageCount)

// ✅ dynamic fields (fix di sini)
def desc = WS.getElementPropertyValue(respons, 'description')
assert desc != null
assert desc.length() > 0

def exc = WS.getElementPropertyValue(respons, 'excerpt')
assert exc != null
assert exc.length() > 0

