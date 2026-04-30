<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>POST Books</name>
   <tag></tag>
   <elementGuidId>7a36e797-b461-4daf-bca4-93dd165b9db2</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>0</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n  \&quot;title\&quot;: \&quot;${title}\&quot;,\n  \&quot;description\&quot;: \&quot;${description}\&quot;,\n  \&quot;pageCount\&quot;: \&quot;${pageCount}\&quot;,\n  \&quot;excerpt\&quot;: \&quot;${excerpt}\&quot;,\n  \&quot;publishDate\&quot;: \&quot;${publishDate}\&quot;\n}&quot;,
  &quot;contentType&quot;: &quot;application/json&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>5933c229-7125-4f17-af64-a025fb28f38a</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.4.3</katalonVersion>
   <maxResponseSize>0</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>POST</restRequestMethod>
   <restUrl>${GlobalVariable.baseUrl}/api/v1/Books</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>0</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>'Buku Belajar'</defaultValue>
      <description></description>
      <id>3ee8c00f-d056-4f0c-ba0c-fe34fd2c341a</id>
      <masked>false</masked>
      <name>title</name>
   </variables>
   <variables>
      <defaultValue>'Buku Sekolah'</defaultValue>
      <description></description>
      <id>9ea7313e-6e53-479f-be55-7c27f8ffbc19</id>
      <masked>false</masked>
      <name>description</name>
   </variables>
   <variables>
      <defaultValue>'5'</defaultValue>
      <description></description>
      <id>42882a32-6ef1-4053-8ae2-35ae3b149653</id>
      <masked>false</masked>
      <name>pageCount</name>
   </variables>
   <variables>
      <defaultValue>'Belajar Membaca'</defaultValue>
      <description></description>
      <id>123000e7-80b5-4052-90cc-5b24ea2a468c</id>
      <masked>false</masked>
      <name>excerpt</name>
   </variables>
   <variables>
      <defaultValue>'2026-04-17T02:30:25.399Z'</defaultValue>
      <description></description>
      <id>5aa0c0d8-cff9-4fd7-be32-ee8196491af3</id>
      <masked>false</masked>
      <name>publishDate</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()

ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()

WS.verifyResponseStatusCode(response, 200)

assertThat(response.getStatusCode()).isEqualTo(200)
WS.verifyElementPropertyValue(response, 'id', 0)
WS.verifyElementPropertyValue(response, 'title', &quot;Buku Belajar&quot;)
WS.verifyElementPropertyValue(response, 'description', &quot;Buku Sekolah&quot;)</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
